//! TIMER0 time driver for Hasard time, behind the `time-driver` feature.
//!
//! `now()` reads TIMER0 in up mode from XTAL divided down to `TICK_HZ`
//! (1 MHz by default: `XTAL_HZ / TICK_HZ` must be exact and <= 256).
//! `schedule_wake` arms the RISC-V machine timer (CORET `MTIMECMP`,
//! MTIP) at the same tick rate — configured from the same XTAL/divider
//! via the MCU E907 RTC registers, like the SDK `CPU_Set_MTimer_CLK` —
//! so a sleeping executor wakes at the deadline instead of polling
//! [`Timer0Driver::now`]. TIMER0 compare interrupts are not used: parts
//! of the SDK examples only ever exercise them in preload mode, while
//! the machine-timer path is the standard RISC-V trap route.
//!
//! The driver is a singleton: hardware state and wakeup bookkeeping are
//! module-level statics, so use exactly one instance (the usual
//! `time_driver_impl!` static):
//!
//! ```rust,ignore
//! use hasard_bl61x_hal::time_driver::Timer0Driver;
//! use hasard_time_driver::time_driver_impl;
//!
//! time_driver_impl!(static TIME_DRIVER: Timer0Driver = Timer0Driver::new());
//!
//! // in main, before creating tasks:
//! TIME_DRIVER.init(&peripherals.glb);
//! ```
//!
//! The application must enable the matching `hasard-time-driver` tick
//! feature (e.g. `tick-hz-1_000_000` for the default 1 MHz tick) so
//! `hasard-time` converts durations with the same tick rate. The
//! `time-driver` feature implies `i2c-irq` (CLIC runtime, which also
//! enables machine interrupts) and a `critical-section` implementation
//! for the wakeup slot.

use core::cell::RefCell;
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use core::task::Waker;

use hasard_time_driver::Driver;

use crate::pac;

/// TIMER0 clock source code for XTAL (SDK `TIMER_CLKSRC_XTAL`).
const TIMER_CLKSRC_XTAL: u8 = 3;

/// CORET (machine timer) base address (SDK `CORET_BASE`).
const CORET_BASE: usize = 0xE000_4000;
/// `MTIMECMP` offset (64-bit compare at base + 0).
const MTIMECMP: usize = CORET_BASE;
/// `MTIME` offset (64-bit counter; SDK `CORET_Type` layout).
const MTIME: usize = CORET_BASE + 0x7FF4;

static LAST_TICKS: AtomicU32 = AtomicU32::new(0);
static HIGH_TICKS: AtomicU32 = AtomicU32::new(0);
static TIME_LOCK: AtomicBool = AtomicBool::new(false);

/// Waker parked by the latest `schedule_wake` call.
static WAKE_WAKER: critical_section::Mutex<RefCell<Option<Waker>>> =
    critical_section::Mutex::new(RefCell::new(None));

fn timer() -> pac::Timer {
    unsafe { pac::Timer::steal() }
}

unsafe fn read32(addr: usize) -> u32 {
    unsafe { core::ptr::read_volatile(addr as *const u32) }
}

unsafe fn write32(addr: usize, value: u32) {
    unsafe { core::ptr::write_volatile(addr as *mut u32, value) }
}

fn read_mtime() -> u64 {
    loop {
        let hi1 = unsafe { read32(MTIME + 4) };
        let lo = unsafe { read32(MTIME) };
        let hi2 = unsafe { read32(MTIME + 4) };
        if hi1 == hi2 {
            return (u64::from(hi2) << 32) | u64::from(lo);
        }
    }
}

fn write_mtimecmp(value: u64) {
    // High half first so a firing compare can never be armed halfway.
    unsafe {
        write32(MTIMECMP + 4, (value >> 32) as u32);
        write32(MTIMECMP, value as u32);
    }
}

/// Machine-timer handler entry, called from the CLIC dispatch on core
/// code 7: disarm the compare and wake the parked task.
pub(crate) fn mtimer_wake() {
    write_mtimecmp(u64::MAX);
    let waker = critical_section::with(|cs| WAKE_WAKER.borrow(cs).borrow_mut().take());
    if let Some(waker) = waker {
        waker.wake();
    }
}

/// Hasard time driver on TIMER0. Defaults: 40 MHz XTAL, 1 MHz tick.
pub struct Timer0Driver<const XTAL_HZ: u32 = 40_000_000, const TICK_HZ: u32 = 1_000_000>;

impl<const XTAL_HZ: u32, const TICK_HZ: u32> Timer0Driver<XTAL_HZ, TICK_HZ> {
    /// Creates the (singleton) driver. The matching
    /// `hasard-time-driver` tick feature must be enabled by the
    /// application (see module docs).
    pub const fn new() -> Self {
        Self
    }

    /// Initialises the CLIC runtime, the machine timer (same tick rate
    /// as TIMER0 below) and TIMER0 counting up at `TICK_HZ`. Must be
    /// called once before [`Driver::now`] is relied on.
    pub fn init(&self, glb: &pac::Glb) {
        crate::interrupt::init();
        debug_assert!(XTAL_HZ.is_multiple_of(TICK_HZ) && XTAL_HZ / TICK_HZ <= 256);

        // Machine timer clock: XCLK source, divider XTAL/TICK,
        // enabled (SDK `CPU_Set_MTimer_CLK` equivalent).
        let misc = unsafe { pac::McuMisc::steal() };
        misc.mcu_e907_rtc().modify(|_, w| unsafe {
            w.reg_mcu_rtc_en().clear_bit();
            w.reg_mcu_rtc_clk_sel().bit(false);
            w.reg_mcu_rtc_div().bits((XTAL_HZ / TICK_HZ - 1) as u16);
            w.reg_mcu_rtc_en().set_bit()
        });
        write_mtimecmp(u64::MAX);
        unsafe {
            // `mie.MTIE` (bit 7).
            core::arch::asm!("csrs mie, {0}", in(reg) 1usize << 7, options(nostack, nomem));
        }

        glb.cgen_cfg1().modify(|_, w| w.cgen_s1a_timer().set_bit());

        let t = timer();
        t.timer_tcer().modify(|_, w| w.timer0_en().clear_bit());
        t.timer_tccr()
            .modify(|_, w| unsafe { w.timer_cs_0().bits(TIMER_CLKSRC_XTAL) });
        t.timer_tcdr()
            .modify(|_, w| unsafe { w.timer_tcdr0().bits((XTAL_HZ / TICK_HZ - 1) as u8) });
        t.timer_tcmr().modify(|_, w| w.timer0_mode().set_bit());
        t.timer_tmr0_0()
            .write(|w| unsafe { w.timer_tmr0_0().bits(u32::MAX) });
        t.timer_tmr0_1()
            .write(|w| unsafe { w.timer_tmr0_1().bits(u32::MAX) });
        t.timer_tmr0_2()
            .write(|w| unsafe { w.timer_tmr0_2().bits(u32::MAX) });
        t.timer_ticr0().write(|w| w.timer_tclr0_0().set_bit());
        t.timer_tier0().modify(|_, w| w.timer_tier0_0().clear_bit());
        t.timer_tcer().modify(|_, w| w.timer0_en().set_bit());
    }
}

impl<const XTAL_HZ: u32, const TICK_HZ: u32> Default for Timer0Driver<XTAL_HZ, TICK_HZ> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const XTAL_HZ: u32, const TICK_HZ: u32> Driver for Timer0Driver<XTAL_HZ, TICK_HZ> {
    fn now(&self) -> u64 {
        while TIME_LOCK
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            core::hint::spin_loop();
        }

        let low = timer().timer_tcr0().read().timer_tcr0_cnt().bits();
        let last = LAST_TICKS.load(Ordering::Relaxed);
        let mut high = HIGH_TICKS.load(Ordering::Relaxed);
        if low < last {
            high = high.wrapping_add(1);
            HIGH_TICKS.store(high, Ordering::Relaxed);
        }
        LAST_TICKS.store(low, Ordering::Relaxed);
        TIME_LOCK.store(false, Ordering::Release);

        (u64::from(high) << 32) | u64::from(low)
    }

    fn schedule_wake(&self, at: u64, waker: &Waker) {
        let now = self.now();
        if at <= now.saturating_add(2) {
            waker.wake_by_ref();
            return;
        }
        critical_section::with(|cs| {
            *WAKE_WAKER.borrow(cs).borrow_mut() = Some(waker.clone());
        });
        let delta = at - now;
        write_mtimecmp(read_mtime().wrapping_add(delta));
    }
}

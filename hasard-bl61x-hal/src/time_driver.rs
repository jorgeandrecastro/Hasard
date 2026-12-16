//! TIMER0 time driver for Hasard time, behind the `time-driver` feature.
//!
//! `now()` reads TIMER0 in up mode from XTAL divided down to `TICK_HZ`
//! (1 MHz by default: `XTAL_HZ / TICK_HZ` must be exact and <= 256).
//! `schedule_wake` arms TIMER0 compare 0 (CLIC line 52) at the
//! deadline, so a sleeping executor wakes at the deadline instead of
//! polling [`Timer0Driver::now`]. The CORET systimer compare is
//! deliberately not used: on BL616 its trap (CLIC line 7) re-traps at
//! `mret` and starves the main context (verified on hardware with
//! register-level probes), while TIMER0 compare follows the regular
//! peripheral CLIC path.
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

static LAST_TICKS: AtomicU32 = AtomicU32::new(0);
static HIGH_TICKS: AtomicU32 = AtomicU32::new(0);
static TIME_LOCK: AtomicBool = AtomicBool::new(false);

/// Waker parked by the latest `schedule_wake` call.
static WAKE_WAKER: critical_section::Mutex<RefCell<Option<Waker>>> =
    critical_section::Mutex::new(RefCell::new(None));

fn timer() -> pac::Timer {
    unsafe { pac::Timer::steal() }
}

/// Backup re-arm distance (timer ticks, 1 MHz default => 10 ms) used after
/// every compare wake so a lost executor wake cannot sleep forever.
const BACKUP_TICKS: u32 = 10_000;

/// TIMER0 compare-0 handler, bound to CLIC line 52 in [`Timer0Driver::init`]:
/// mask the compare interrupt (deasserting the level line), clear its
/// latched status, and wake the parked task.
extern "C" fn timer0_wake() {
    let t = timer();
    // Raw counter read (never `Driver::now`): the trap may have
    // preempted `now` while holding TIME_LOCK.
    let now = t.timer_tcr0().read().timer_tcr0_cnt().bits();
    // Re-arm a short backup instead of leaving the compare disarmed: a
    // wake landing between the executor's signal check and `wfi` would
    // otherwise sleep forever. With this backup the `wfi` always has a
    // pending timer within BACKUP_TICKS.
    t.timer_tmr0_0()
        .write(|w| unsafe { w.timer_tmr0_0().bits(now.wrapping_add(BACKUP_TICKS)) });
    t.timer_tier0().modify(|_, w| w.timer_tier0_0().clear_bit());
    t.timer_ticr0().write(|w| w.timer_tclr0_0().set_bit());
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

    /// Initialises the CLIC runtime and TIMER0 counting up at `TICK_HZ`
    /// with compare 0 bound for [`Driver::schedule_wake`]. Must be
    /// called once before [`Driver::now`] is relied on.
    pub fn init(&self, glb: &pac::Glb) {
        crate::interrupt::init();
        debug_assert!(XTAL_HZ.is_multiple_of(TICK_HZ) && XTAL_HZ / TICK_HZ <= 256);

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

        // Compare 0 stays masked in TIMER0 (`tier0_0` = 0) until the
        // first `schedule_wake` arms a deadline and unmasks it.
        crate::interrupt::bind(
            crate::interrupt::ExternalInterrupt::TIMER0_CH0,
            timer0_wake,
            crate::interrupt::Priority::DEFAULT,
        );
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
        // Arm TIMER0 compare 0 at the deadline (SDK programs the match
        // value two ticks early), clear any latched status, then unmask
        // the compare interrupt so its CLIC trap wakes the task.
        let t = timer();
        t.timer_tmr0_0()
            .write(|w| unsafe { w.timer_tmr0_0().bits((at as u32).wrapping_sub(2)) });
        t.timer_ticr0().write(|w| w.timer_tclr0_0().set_bit());
        t.timer_tier0().modify(|_, w| w.timer_tier0_0().set_bit());
        // Re-enable the one-shot CLIC line disabled by the last wake.
        crate::interrupt::set_line_enabled(crate::interrupt::ExternalInterrupt::TIMER0_CH0 as usize, true);
    }
}

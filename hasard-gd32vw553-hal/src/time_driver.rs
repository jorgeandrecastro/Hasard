//! SysTimer time driver for Hasard time, behind the `time-driver`
//! feature.
//!
//! `now()` reads the N307 SysTimer `MTIMER` (true 64-bit counter at
//! `0xD1000000`, clocked from the system clock with
//! `MTIMECTL.CLKSRC=1`) and converts cycles to driver ticks.
//! `schedule_wake` arms `MTIMERCMP`; its compare interrupt (ECLIC
//! line 7) wakes every parked task (up to 4 concurrent timers,
//! deduplicated by `Waker::will_wake`). The handler re-arms a short
//! backup compare, or parks the compare at `u64::MAX` when nobody is
//! waiting, mirroring the BL61x TIMER0 driver's backup strategy.
//!
//! The driver is a singleton: the parked wakers are module-level
//! statics, so use exactly one instance (the usual
//! `time_driver_impl!` static):
//!
//! ```rust,ignore
//! use hasard_gd32vw553_hal::time_driver::SysTimerDriver;
//! use hasard_time_driver::time_driver_impl;
//!
//! time_driver_impl!(static TIME_DRIVER: SysTimerDriver = SysTimerDriver::new());
//! // in main, before creating tasks: TIME_DRIVER.init();
//! ```
//!
//! The application must enable the matching `hasard-time-driver` tick
//! feature (e.g. `tick-hz-1_000_000`) so `hasard-time` converts
//! durations with the same tick rate. `SYSTIMER_HZ` must be the actual
//! MTIMER frequency (system clock with CLKSRC=1; 16 MHz at reset).

use core::cell::RefCell;
use core::task::Waker;

use hasard_time_driver::Driver;

use crate::pac;

/// SysTimer base (NMSIS `__SYSTIMER_BASEADDR`).
const SYSTIMER_BASE: usize = pac::memory_map::SYSTIMER_BASE;
/// `MTIMER` counter register offset.
const MTIMER: usize = SYSTIMER_BASE;
/// `MTIMERCMP` compare register offset.
const MTIMERCMP: usize = SYSTIMER_BASE + 0x8;
/// `MTIMECTL` register offset.
const MTIMECTL: usize = SYSTIMER_BASE + 0xFF8;

/// `MTIMECTL.CLKSRC` (system clock) bit.
const MTIMECTL_CLKSRC: u32 = 1 << 2;
/// ECLIC line of the SysTimer compare interrupt.
const TIMER_LINE: usize = 7;

/// Backup re-arm distance in driver ticks (1 MHz tick => 10 ms).
const BACKUP_TICKS: u64 = 10_000;

/// Parked wakers, one slot per waiting task (deduplicated by
/// `Waker::will_wake`). A single slot loses wakes as soon as two
/// tasks park on `Timer` concurrently (e.g. an LED task and an OLED
/// task in the `quirky-async` template): the second registration
/// overwrites the first task's waker and it never wakes again.
const WAKE_SLOTS: usize = 4;
static WAKE_WAKERS: critical_section::Mutex<RefCell<[Option<Waker>; WAKE_SLOTS]>> =
    critical_section::Mutex::new(RefCell::new([None, None, None, None]));

unsafe fn read_u32(addr: usize) -> u32 {
    unsafe { core::ptr::read_volatile(addr as *const u32) }
}

unsafe fn write_u32(addr: usize, value: u32) {
    unsafe { core::ptr::write_volatile(addr as *mut u32, value) }
}

/// Reads a 64-bit SysTimer register with a hi/lo/hi consistency retry.
unsafe fn read64(addr: usize) -> u64 {
    loop {
        let hi1 = unsafe { read_u32(addr + 4) };
        let lo = unsafe { read_u32(addr) };
        let hi2 = unsafe { read_u32(addr + 4) };
        if hi1 == hi2 {
            return (u64::from(hi1) << 32) | u64::from(lo);
        }
    }
}

/// Writes `MTIMERCMP` without a spurious-fire window: preload the low
/// half to all-ones, then high, then the real low half (CLINT-safe
/// sequence; on overflow of the low half the compare is pushed out of
/// the way before the high half moves).
unsafe fn write_compare(cycles: u64) {
    unsafe {
        write_u32(MTIMERCMP, u32::MAX);
        write_u32(MTIMERCMP + 4, (cycles >> 32) as u32);
        write_u32(MTIMERCMP, cycles as u32);
    }
}

fn cycles_now() -> u64 {
    unsafe { read64(MTIMER) }
}

/// SysTimer compare handler, bound to ECLIC line 7 in
/// [`SysTimerDriver::init`]: take every parked waker and wake it
/// (spurious wakes are harmless: tasks re-poll and re-register if
/// their deadline has not passed), then re-arm a short backup
/// compare — or park the compare at `u64::MAX` when nobody is
/// waiting, so an idle system does not wake every backup interval.
extern "C" fn systimer_wake<const SYSTIMER_HZ: u32, const TICK_HZ: u32>() {
    // Raw cycle read (never `Driver::now`): conversion is pure, but keep
    // the handler free of any locking the interrupted code might hold.
    let now_cycles = cycles_now();
    let wakers = critical_section::with(|cs| core::mem::take(&mut *WAKE_WAKERS.borrow(cs).borrow_mut()));
    let any = wakers.iter().any(Option::is_some);
    let backup_cycles = BACKUP_TICKS * u64::from(SYSTIMER_HZ) / u64::from(TICK_HZ);
    unsafe {
        if any {
            write_compare(now_cycles.wrapping_add(backup_cycles));
        } else {
            write_compare(u64::MAX);
        }
    }
    for waker in wakers {
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

/// Hasard time driver on the N307 SysTimer. Defaults: 16 MHz MTIMER
/// (reset IRC16M), 1 MHz tick.
pub struct SysTimerDriver<const SYSTIMER_HZ: u32 = 16_000_000, const TICK_HZ: u32 = 1_000_000>;

impl<const SYSTIMER_HZ: u32, const TICK_HZ: u32> SysTimerDriver<SYSTIMER_HZ, TICK_HZ> {
    /// Creates the (singleton) driver. The matching
    /// `hasard-time-driver` tick feature must be enabled by the
    /// application (see module docs).
    pub const fn new() -> Self {
        Self
    }

    /// Initialises the ECLIC runtime and the SysTimer compare for
    /// [`Driver::schedule_wake`]. Must be called once before
    /// [`Driver::now`] is relied on for deadlines.
    pub fn init(&self) {
        crate::interrupt::init();
        debug_assert!(TICK_HZ != 0 && SYSTIMER_HZ % TICK_HZ == 0);
        unsafe {
            // MTIMECTL: CLKSRC=1 (system clock), TIMESTOP=0 (running),
            // CMPCLREN=0 (no auto-clear of MTIMER at compare match).
            write_u32(MTIMECTL, MTIMECTL_CLKSRC);
            // Park the compare far in the future until the first wake.
            write_compare(u64::MAX);
        }
        crate::interrupt::bind_line(
            TIMER_LINE,
            systimer_wake::<SYSTIMER_HZ, TICK_HZ>,
            crate::interrupt::Priority::DEFAULT,
        );
        // Line stays enabled; with the compare parked at u64::MAX it
        // simply never fires until the first schedule_wake arms it.
    }

    fn cycles_to_ticks(&self, cycles: u64) -> u64 {
        (u128::from(cycles) * u128::from(TICK_HZ) / u128::from(SYSTIMER_HZ)) as u64
    }

    fn ticks_to_cycles(&self, ticks: u64) -> u64 {
        (u128::from(ticks) * u128::from(SYSTIMER_HZ) / u128::from(TICK_HZ)) as u64
    }
}

impl<const SYSTIMER_HZ: u32, const TICK_HZ: u32> Default for SysTimerDriver<SYSTIMER_HZ, TICK_HZ> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const SYSTIMER_HZ: u32, const TICK_HZ: u32> Driver for SysTimerDriver<SYSTIMER_HZ, TICK_HZ> {
    fn now(&self) -> u64 {
        self.cycles_to_ticks(cycles_now())
    }

    fn schedule_wake(&self, at: u64, waker: &Waker) {
        let now = self.now();
        if at <= now.saturating_add(2) {
            waker.wake_by_ref();
            return;
        }
        let parked = critical_section::with(|cs| {
            let mut slots = WAKE_WAKERS.borrow(cs).borrow_mut();
            // Same task re-registering: replace its slot in place.
            for slot in slots.iter_mut() {
                if slot.as_ref().is_some_and(|w| w.will_wake(waker)) {
                    *slot = Some(waker.clone());
                    return true;
                }
            }
            for slot in slots.iter_mut() {
                if slot.is_none() {
                    *slot = Some(waker.clone());
                    return true;
                }
            }
            false
        });
        if !parked {
            // All slots busy with other tasks: wake immediately so the
            // caller re-polls instead of sleeping forever (degraded
            // busy-wait until a slot frees up).
            waker.wake_by_ref();
            return;
        }
        unsafe { write_compare(self.ticks_to_cycles(at)) };
    }
}

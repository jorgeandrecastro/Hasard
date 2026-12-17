//! Blocking delay for the BL616, using the free-running TIMER0 counter.
//!
//! Assumes TIMER0 counts at 1 MHz (the default of the `time-driver`), i.e.
//! one microsecond per tick. It only reads the counter, so it can run
//! alongside the time driver (which owns the TIMER0 compare).

use crate::pac;

/// One tick of the delay counter, in nanoseconds (1 MHz default).
const TICK_NS: u32 = 1_000;

fn counter() -> u32 {
    // SAFETY: TIMER0 counter register (PAC).
    unsafe { pac::Timer::steal() }
        .timer_tcr0()
        .read()
        .timer_tcr0_cnt()
        .bits()
}

/// Busy-wait delay on TIMER0.
#[derive(Clone, Copy, Debug, Default)]
pub struct Delay;

impl Delay {
    /// Creates the delay.
    pub const fn new() -> Self {
        Self
    }

    /// Busy-waits for `ms` milliseconds.
    pub fn delay_ms(&mut self, ms: u32) {
        for _ in 0..ms {
            self.delay_us(1000);
        }
    }

    /// Busy-waits for `us` microseconds.
    pub fn delay_us(&mut self, us: u32) {
        embedded_hal::delay::DelayNs::delay_ns(self, us.saturating_mul(1000));
    }
}

impl embedded_hal::delay::DelayNs for Delay {
    fn delay_ns(&mut self, ns: u32) {
        let ticks = ns.div_ceil(TICK_NS);
        let start = counter();
        while counter().wrapping_sub(start) < ticks {
            core::hint::spin_loop();
        }
    }
}

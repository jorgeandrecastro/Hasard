//! Blocking delay on the N307 SysTimer `MTIMER` counter.
//!
//! `MTIMER` is a free-running 64-bit counter at `0xD1000000`. Creating
//! a [`Delay`] selects the system-clock source (`MTIMECTL.CLKSRC=1`,
//! running) if not already set, matching the SysTimer time driver.
//! The counter frequency must match `SYSTIMER_HZ` (16 MHz at reset).

use crate::pac;

/// SysTimer base (NMSIS `__SYSTIMER_BASEADDR`).
const SYSTIMER_BASE: usize = pac::memory_map::SYSTIMER_BASE;
/// `MTIMER` counter register offset.
const MTIMER: usize = SYSTIMER_BASE;
/// `MTIMECTL` register offset.
const MTIMECTL: usize = SYSTIMER_BASE + 0xFF8;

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

fn counter() -> u64 {
    unsafe { read64(MTIMER) }
}

/// Busy-wait delay on the SysTimer counter.
#[derive(Clone, Copy, Debug)]
pub struct Delay<const SYSTIMER_HZ: u32 = 16_000_000>;

impl<const SYSTIMER_HZ: u32> Delay<SYSTIMER_HZ> {
    /// Creates the delay, selecting the system-clock source for MTIMER
    /// (`MTIMECTL.CLKSRC=1`, timer running) as the SDK startup does.
    pub fn new() -> Self {
        unsafe {
            // TIMESTOP (bit 0) = 0 (running), CMPCLREN (bit 1) = 0 (no
            // auto-clear), CLKSRC (bit 2) = 1 (system clock).
            let mut ctl = read_u32(MTIMECTL);
            ctl &= !(1 << 0 | 1 << 1);
            ctl |= 1 << 2;
            write_u32(MTIMECTL, ctl);
        }
        Self
    }

    /// Busy-waits for `us` microseconds.
    pub fn delay_us(&mut self, us: u32) {
        embedded_hal::delay::DelayNs::delay_ns(self, us.saturating_mul(1000));
    }

    /// Busy-waits for `ms` milliseconds.
    pub fn delay_ms(&mut self, ms: u32) {
        for _ in 0..ms {
            self.delay_us(1000);
        }
    }
}

impl<const SYSTIMER_HZ: u32> Default for Delay<SYSTIMER_HZ> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const SYSTIMER_HZ: u32> embedded_hal::delay::DelayNs for Delay<SYSTIMER_HZ> {
    fn delay_ns(&mut self, ns: u32) {
        let ticks = (u64::from(ns) * u64::from(SYSTIMER_HZ)) / 1_000_000_000;
        if ticks == 0 {
            return;
        }
        let start = counter();
        while counter().wrapping_sub(start) < ticks {
            core::hint::spin_loop();
        }
    }
}

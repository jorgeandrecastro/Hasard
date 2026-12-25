//! General-purpose timers (TIMG0/TIMG1), one 54-bit counter each (ESP32-C3).
//!
//! Minimal blocking API: configure divider + direction, read counter, reset.
//! Source clock is APB (80 MHz) by default.

use core::fmt;
use core::sync::atomic::{AtomicBool, Ordering};

use crate::pac;

const APB_HZ: u32 = 80_000_000;
static IN_USE: [AtomicBool; 2] = [AtomicBool::new(false), AtomicBool::new(false)];

fn acquire(idx: usize) -> Result<(), Error> {
    if IN_USE[idx].load(Ordering::Acquire) {
        return Err(Error::InUse);
    }
    IN_USE[idx].store(true, Ordering::Release);
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum TimerGroup {
    Timg0,
    Timg1,
}

impl TimerGroup {
    const fn idx(self) -> usize {
        match self {
            Self::Timg0 => 0,
            Self::Timg1 => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Error {
    InUse,
    InvalidDivider,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InUse => "timer already in use",
            Self::InvalidDivider => "divider must be >= 2",
        })
    }
}
impl core::error::Error for Error {}

/// A general-purpose timer (TIMGx, timer 0).
pub struct Timer {
    group: TimerGroup,
}

impl Timer {
    pub fn new(group: TimerGroup) -> Result<Self, Error> {
        acquire(group.idx())?;
        let t = Self { group };
        t.enable_clock();
        Ok(t)
    }

    fn regs0(&self) -> pac::TIMG0 {
        unsafe { pac::TIMG0::steal() }
    }
    fn regs1(&self) -> pac::TIMG1 {
        unsafe { pac::TIMG1::steal() }
    }

    fn enable_clock(&self) {
        let system = unsafe { pac::SYSTEM::steal() };
        match self.group {
            TimerGroup::Timg0 => {
                system
                    .perip_clk_en0()
                    .modify(|_, w| {
                        w.timergroup_clk_en().set_bit();
                        w.timers_clk_en().set_bit();
                        w
                    });
                system
                    .perip_rst_en0()
                    .modify(|_, w| w.timergroup_rst().clear_bit());
                let regs = self.regs0();
                regs.regclk().modify(|_, w| {
                    w.clk_en().set_bit();
                    w.timer_clk_is_active().set_bit();
                    w
                });
            }
            TimerGroup::Timg1 => {
                system
                    .perip_clk_en0()
                    .modify(|_, w| {
                        w.timergroup1_clk_en().set_bit();
                        w.timers_clk_en().set_bit();
                        w
                    });
                system
                    .perip_rst_en0()
                    .modify(|_, w| w.timergroup1_rst().clear_bit());
                let regs = self.regs1();
                regs.regclk().modify(|_, w| {
                    w.clk_en().set_bit();
                    w.timer_clk_is_active().set_bit();
                    w
                });
            }
        }
    }

    /// Configure and start counting up at `APB_HZ / divider` Hz.
    pub fn start(&mut self, divider: u16) -> Result<(), Error> {
        if divider < 2 {
            return Err(Error::InvalidDivider);
        }
        match self.group {
            TimerGroup::Timg0 => {
                let regs = self.regs0();
                let t = regs.t(0);
                t.config().modify(|_, w| unsafe {
                    w.en().clear_bit();
                    w.increase().set_bit();
                    w.autoreload().clear_bit();
                    w.use_xtal().clear_bit(); // APB 80 MHz
                    w.divider().bits(divider);
                    w.divcnt_rst().set_bit();
                    w
                });
                t.loadlo().write(|w| unsafe { w.load_lo().bits(0) });
                t.loadhi().write(|w| unsafe { w.load_hi().bits(0) });
                t.load().write(|w| unsafe { w.load().bits(0) });
                t.config().modify(|_, w| w.en().set_bit());
            }
            TimerGroup::Timg1 => {
                let regs = self.regs1();
                let t = regs.t(0);
                t.config().modify(|_, w| unsafe {
                    w.en().clear_bit();
                    w.increase().set_bit();
                    w.autoreload().clear_bit();
                    w.use_xtal().clear_bit(); // APB 80 MHz
                    w.divider().bits(divider);
                    w.divcnt_rst().set_bit();
                    w
                });
                t.loadlo().write(|w| unsafe { w.load_lo().bits(0) });
                t.loadhi().write(|w| unsafe { w.load_hi().bits(0) });
                t.load().write(|w| unsafe { w.load().bits(0) });
                t.config().modify(|_, w| w.en().set_bit());
            }
        }
        Ok(())
    }

    /// Read current counter value (64-bit, lower 54 bits used).
    pub fn now(&self) -> u64 {
        match self.group {
            TimerGroup::Timg0 => {
                let regs = self.regs0();
                let t = regs.t(0);
                t.update().write(|w| w.update().set_bit());
                while t.update().read().update().bit_is_set() {}
                let lo = t.lo().read().bits() as u64;
                let hi = t.hi().read().bits() as u64;
                (hi << 32) | lo
            }
            TimerGroup::Timg1 => {
                let regs = self.regs1();
                let t = regs.t(0);
                t.update().write(|w| w.update().set_bit());
                while t.update().read().update().bit_is_set() {}
                let lo = t.lo().read().bits() as u64;
                let hi = t.hi().read().bits() as u64;
                (hi << 32) | lo
            }
        }
    }

    pub fn stop(&mut self) {
        match self.group {
            TimerGroup::Timg0 => {
                let regs = self.regs0();
                regs.t(0).config().modify(|_, w| w.en().clear_bit());
            }
            TimerGroup::Timg1 => {
                let regs = self.regs1();
                regs.t(0).config().modify(|_, w| w.en().clear_bit());
            }
        }
    }

    /// Tick frequency for a given divider.
    pub const fn tick_hz(divider: u16) -> u32 {
        APB_HZ / (divider as u32)
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        self.stop();
        IN_USE[self.group.idx()].store(false, Ordering::Release);
    }
}

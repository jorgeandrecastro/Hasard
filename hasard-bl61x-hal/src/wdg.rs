//! Watchdog timer (TIMER peripheral WDT) for BL616.
//!
//! Minimal driver: configure clock/mode/compare, start/stop/feed. In
//! [`Mode::Reset`] an expired counter resets the chip. In [`Mode::Interrupt`]
//! it asserts the WDT interrupt status (not wired to a CLIC handler here).
//!
//! The WDT registers live in the TIMER peripheral block but are independent of
//! TIMER0/TIMER1 channels, so this can coexist with [`crate::time_driver::Timer0Driver`].

use crate::pac;

/// Watchdog clock source (`timer_tccr.cs_wdt`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum ClockSource {
    /// 32 kHz.
    Bclk32k = 1,
    /// 1 kHz.
    K1 = 2,
    /// XTAL.
    Xtal = 3,
    /// No clock.
    None = 5,
}

/// Watchdog expiry action.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mode {
    /// Assert watchdog interrupt status.
    Interrupt,
    /// Reset the system.
    Reset,
}

/// Watchdog configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Config {
    pub clock_source: ClockSource,
    /// Clock divider (0..=255).
    pub clock_div: u8,
    /// Compare value (counter match).
    pub comp_val: u16,
    pub mode: Mode,
}

impl Config {
    /// 1 kHz clock, div 0, ~3s timeout, reset mode.
    pub const fn reset_1k_3s() -> Self {
        Self {
            clock_source: ClockSource::K1,
            clock_div: 0,
            comp_val: 3000,
            mode: Mode::Reset,
        }
    }
}

/// Watchdog handle.
///
/// Uses the WDT registers inside the TIMER peripheral block. This does not
/// touch TIMER0/TIMER1 channels, so it can coexist with the TIMER0 time driver.
pub struct Watchdog {
    timer: pac::Timer,
}

impl Watchdog {
    /// Configure the watchdog from a stolen TIMER peripheral. Does not start it.
    ///
    /// # Safety
    /// TIMER0/TIMER1 channel registers must not be concurrently reconfigured in
    /// conflicting ways. Safe to use alongside [`crate::time_driver::Timer0Driver`]
    /// (WDT registers are separate).
    pub unsafe fn steal(config: Config) -> Self {
        let wdg = Self {
            timer: unsafe { pac::Timer::steal() },
        };
        wdg.init(config);
        wdg
    }

    fn unlock(&self) {
        self.timer.timer_wfar().write(|w| unsafe { w.bits(0xBABA) });
        self.timer.timer_wsar().write(|w| unsafe { w.bits(0xEB10) });
    }

    fn init(&self, config: Config) {
        let glb = unsafe { &*pac::Glb::ptr() };
        glb.cgen_cfg1().modify(|_, w| w.cgen_s1a_timer().set_bit());
        let t = &self.timer;

        // disable + set mode (single unlock window, matches SDK)
        self.unlock();
        t.timer_wmer().modify(|_, w| {
            w.timer_we().clear_bit();
            match config.mode {
                Mode::Interrupt => w.timer_wrie().clear_bit(),
                Mode::Reset => w.timer_wrie().set_bit(),
            }
        });

        // clock source / divider
        t.timer_tccr()
            .modify(|_, w| unsafe { w.timer_cs_wdt().bits(config.clock_source as u8) });
        t.timer_tcdr()
            .modify(|_, w| unsafe { w.timer_wcdr().bits(config.clock_div) });

        // clear counter
        self.unlock();
        t.timer_wcr().write(|w| w.timer_wcr().set_bit());

        // compare value
        self.unlock();
        t.timer_wmr()
            .modify(|_, w| unsafe { w.timer_wmr().bits(config.comp_val) });
    }

    /// Start (enable) the watchdog.
    pub fn start(&mut self) {
        self.unlock();
        self.timer.timer_wmer().modify(|_, w| w.timer_we().set_bit());
    }

    /// Stop (disable) the watchdog.
    pub fn stop(&mut self) {
        self.unlock();
        self.timer.timer_wmer().modify(|_, w| w.timer_we().clear_bit());
    }

    /// Feed/reset the counter to zero.
    pub fn feed(&mut self) {
        self.unlock();
        self.timer.timer_wcr().write(|w| w.timer_wcr().set_bit());
    }

    /// Current counter value.
    pub fn counter(&self) -> u16 {
        self.timer.timer_wvr().read().timer_wdt_cnt().bits()
    }

    /// Clear compare interrupt status.
    pub fn clear_interrupt(&mut self) {
        self.unlock();
        self.timer.timer_wicr().write(|w| w.timer_wiclr().set_bit());
    }
}

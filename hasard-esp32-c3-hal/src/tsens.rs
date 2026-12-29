//! Internal temperature sensor (TSENS) for ESP32-C3.
//!
//! Reads the on-chip temperature sensor via `APB_SARADC`. The conversion is
//! immediate (no IRQ / no async wait) — just power up, then read.
//!
//! The temperature is an uncalibrated estimate:
//! `celsius = raw * 0.4386 - (offset * 27.88) - 20.52` (offset -1, default
//! range), as used by esp-hal. Accuracy is limited; use for relative/ambient
//! monitoring, not precision measurement.
//!
//! Note: [`crate::adc::Adc::new`] resets the `APB_SARADC` peripheral; do not
//! construct an [`Adc`](crate::adc::Adc) after the sensor is in use.

use crate::pac;

/// Clock source for TSENS.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ClockSource {
    /// RC_FAST clock.
    RcFast,
    /// XTAL clock (default).
    Xtal,
}

/// Internal temperature sensor.
pub struct Tsens {
    _private: (),
}

impl Tsens {
    /// Enables the TSENS + APB_SARADC clocks, selects the clock source and
    /// powers the sensor up. Wait a few hundred microseconds before the first
    /// reading for the sensor to stabilize.
    pub fn new(clock: ClockSource) -> Self {
        let system = unsafe { pac::SYSTEM::steal() };
        system
            .perip_clk_en0()
            .modify(|_, w| w.apb_saradc_clk_en().set_bit());
        // Do not reset APB_SARADC here: it would disturb an active ADC user.
        system
            .perip_clk_en1()
            .modify(|_, w| w.tsens_clk_en().set_bit());
        system
            .perip_rst_en1()
            .modify(|_, w| w.tsens_rst().clear_bit());

        let regs = unsafe { pac::APB_SARADC::steal() };
        regs.tsens_ctrl2().modify(|_, w| {
            w.tsens_clk_sel().bit(matches!(clock, ClockSource::Xtal))
        });
        regs.apb_tsens_ctrl().modify(|_, w| w.tsens_pu().set_bit());
        Self { _private: () }
    }

    /// Raw sensor value.
    pub fn read_raw(&self) -> u8 {
        let regs = unsafe { pac::APB_SARADC::steal() };
        regs.apb_tsens_ctrl().read().tsens_out().bits()
    }

    /// Temperature in degrees Celsius (uncalibrated estimate).
    pub fn read_celsius(&self) -> f32 {
        let raw = self.read_raw() as f32;
        let offset: f32 = -1.0;
        raw * 0.4386 - offset * 27.88 - 20.52
    }

    /// Powers the sensor down.
    pub fn power_down(&self) {
        let regs = unsafe { pac::APB_SARADC::steal() };
        regs.apb_tsens_ctrl().modify(|_, w| w.tsens_pu().clear_bit());
    }

    /// Powers the sensor back up.
    pub fn power_up(&self) {
        let regs = unsafe { pac::APB_SARADC::steal() };
        regs.apb_tsens_ctrl().modify(|_, w| w.tsens_pu().set_bit());
    }
}

impl Default for Tsens {
    fn default() -> Self {
        Self::new(ClockSource::Xtal)
    }
}

impl Drop for Tsens {
    fn drop(&mut self) {
        self.power_down();
    }
}

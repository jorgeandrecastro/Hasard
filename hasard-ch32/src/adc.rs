//! Blocking one-shot ADC driver for CH32V203 (ADC1).
//!
//! 12-bit, single regular conversion, software trigger. Pins must be configured
//! as [`crate::gpio::Mode::Analog`] before reading.

use core::hint::spin_loop;

use crate::pac;
use crate::rcc;
use pac::adc::vals::{Extsel, SampleTime};
use pac::rcc::vals::Adcpre;

/// ADC error.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Error {
    /// The conversion did not complete in time.
    Timeout,
}

/// ADC1 input channel (CH32V203: PA0..PA7 = 0..7, PB0/PB1 = 8/9).
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[repr(u8)]
pub enum Channel {
    Ch0 = 0,
    Ch1 = 1,
    Ch2 = 2,
    Ch3 = 3,
    Ch4 = 4,
    Ch5 = 5,
    Ch6 = 6,
    Ch7 = 7,
    Ch8 = 8,
    Ch9 = 9,
}

impl Channel {
    pub const fn from_gpio(port: u8, pin: u8) -> Option<Self> {
        match (port, pin) {
            (0, 0) => Some(Self::Ch0),
            (0, 1) => Some(Self::Ch1),
            (0, 2) => Some(Self::Ch2),
            (0, 3) => Some(Self::Ch3),
            (0, 4) => Some(Self::Ch4),
            (0, 5) => Some(Self::Ch5),
            (0, 6) => Some(Self::Ch6),
            (0, 7) => Some(Self::Ch7),
            (1, 0) => Some(Self::Ch8),
            (1, 1) => Some(Self::Ch9),
            _ => None,
        }
    }
}

/// ADC configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Config {
    /// Sample time per channel. Default: 239.5 cycles.
    pub sample_time: SampleTime,
    /// Nominal VDDA in millivolts, used by [`Adc1::read_mv`]. Default: 3300.
    pub vref_mv: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            sample_time: SampleTime::CYCLES239_5,
            vref_mv: 3300,
        }
    }
}

impl Config {
    pub const fn new() -> Self {
        Self {
            sample_time: SampleTime::CYCLES239_5,
            vref_mv: 3300,
        }
    }

    #[must_use]
    pub const fn sample_time(mut self, sample_time: SampleTime) -> Self {
        self.sample_time = sample_time;
        self
    }

    #[must_use]
    pub const fn vref_mv(mut self, vref_mv: u32) -> Self {
        self.vref_mv = vref_mv;
        self
    }
}

/// Blocking ADC1 driver.
pub struct Adc1 {
    adc: pac::adc::Adc,
    config: Config,
}

impl Adc1 {
    /// Enable ADC1 clock, configure prescaler (/8, safe for 8 MHz HSI), and
    /// perform power-up + calibration.
    pub fn new(config: Config) -> Self {
        rcc::set_adc_prescaler(Adcpre::DIV8);
        rcc::enable_adc1();

        let adc = pac::ADC1;
        // Power on.
        adc.ctlr2().modify(|v| v.set_adon(true));
        spin(2000);
        // Reset calibration, then calibrate.
        adc.ctlr2().modify(|v| v.set_rstcal(true));
        while adc.ctlr2().read().rstcal() {
            spin_loop();
        }
        adc.ctlr2().modify(|v| v.set_cal(true));
        while adc.ctlr2().read().cal() {
            spin_loop();
        }

        // Single conversion, software trigger, right-aligned.
        adc.ctlr2().modify(|v| {
            v.set_cont(false);
            v.set_align(false);
            v.set_extsel(Extsel::SWSTART);
            v.set_exttrig(true);
        });
        adc.rsqr1().modify(|v| v.set_l(0)); // 1 conversion

        Self { adc, config }
    }

    /// Read a single raw 12-bit sample (0..4095).
    pub fn read_raw(&mut self, ch: Channel) -> Result<u16, Error> {
        let n = ch as u8;
        // Sample time.
        if n < 10 {
            self.adc.samptr2().modify(|v| v.set_smp(n as usize, self.config.sample_time));
        } else {
            self.adc
                .samptr1()
                .modify(|v| v.set_smp((n - 10) as usize, self.config.sample_time));
        }
        // Select channel as 1st regular conversion.
        self.adc.rsqr3().modify(|v| v.set_sq(0, n));
        // Clear EOC then start (software trigger: ADON=1 when already on).
        self.adc.statr().modify(|v| v.set_eoc(false));
        self.adc.ctlr2().modify(|v| {
            v.set_swstart(true);
            v.set_adon(true);
        });
        // Wait for end of conversion.
        let mut spins: u32 = 0;
        while !self.adc.statr().read().eoc() {
            spins = spins.wrapping_add(1);
            if spins > 2_000_000 {
                return Err(Error::Timeout);
            }
            spin_loop();
        }
        let data = self.adc.rdatar().read().data();
        self.adc.statr().modify(|v| v.set_eoc(false));
        Ok(data)
    }

    /// Read a single sample and convert to millivolts (assumes linear VDDA).
    pub fn read_mv(&mut self, ch: Channel) -> Result<u32, Error> {
        let raw = u32::from(self.read_raw(ch)?);
        Ok((raw * self.config.vref_mv) / 4095)
    }
}

fn spin(n: u32) {
    for _ in 0..n {
        spin_loop();
    }
}

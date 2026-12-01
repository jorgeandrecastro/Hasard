//! Ring oscillator (ROSC) and crystal oscillator (XOSC).

use super::pll::PllConfig;
use crate::pac;

/// ROSC freq range.
#[repr(u16)]
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum RoscRange {
    /// Low range.
    Low = pac::rosc::vals::FreqRange::Low.to_bits(),
    /// Medium range (1.33x low)
    Medium = pac::rosc::vals::FreqRange::Medium.to_bits(),
    /// High range (2x low)
    High = pac::rosc::vals::FreqRange::High.to_bits(),
    /// Too high. Should not be used.
    TooHigh = pac::rosc::vals::FreqRange::Toohigh.to_bits(),
}

/// On-chip ring oscillator configuration.
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct RoscConfig {
    /// Final frequency of the oscillator, after the divider has been applied.
    /// The oscillator has a nominal frequency of 6.5MHz at medium range with
    /// divider 16 and all drive strengths set to 0, other values should be
    /// measured in situ.
    pub hz: u32,
    /// Oscillator range.
    pub range: RoscRange,
    /// Drive strength for oscillator.
    pub drive_strength: [u8; 8],
    /// Output divider.
    pub div: u16,
}

/// Crystal oscillator configuration.
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct XoscConfig {
    /// Final frequency of the oscillator.
    pub hz: u32,
    /// Configuring PLL for the system clock.
    pub sys_pll: Option<PllConfig>,
    /// Configuring PLL for the USB clock.
    pub usb_pll: Option<PllConfig>,
    /// Multiplier for the startup delay.
    pub delay_multiplier: u32,
}

pub(super) fn configure_rosc(config: RoscConfig) -> u32 {
    let p = pac::ROSC;

    p.freqa().write(|w| {
        w.set_passwd(pac::rosc::vals::Passwd::Pass);
        w.set_ds0(config.drive_strength[0]);
        w.set_ds1(config.drive_strength[1]);
        w.set_ds2(config.drive_strength[2]);
        w.set_ds3(config.drive_strength[3]);
    });

    p.freqb().write(|w| {
        w.set_passwd(pac::rosc::vals::Passwd::Pass);
        w.set_ds4(config.drive_strength[4]);
        w.set_ds5(config.drive_strength[5]);
        w.set_ds6(config.drive_strength[6]);
        w.set_ds7(config.drive_strength[7]);
    });

    p.div().write(|w| {
        w.set_div(pac::rosc::vals::Div::from_bits(
            config.div + pac::rosc::vals::Div::Pass.to_bits(),
        ));
    });

    p.ctrl().write(|w| {
        w.set_enable(pac::rosc::vals::Enable::Enable);
        w.set_freq_range(pac::rosc::vals::FreqRange::from_bits(config.range as u16));
    });

    config.hz
}

pub(super) fn start_xosc(crystal_hz: u32, delay_multiplier: u32) {
    let startup_delay = (((crystal_hz / 1000) * delay_multiplier) + 128) / 256;
    pac::XOSC.startup().write(|w| w.set_delay(startup_delay as u16));
    pac::XOSC.ctrl().write(|w| {
        w.set_freq_range(pac::xosc::vals::CtrlFreqRange::_115mhz);
        w.set_enable(pac::xosc::vals::Enable::Enable);
    });
    while !pac::XOSC.status().read().stable() {}
}

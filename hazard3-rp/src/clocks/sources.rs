//! Clock sources and per-clock configuration (ref, sys, peri, usb, adc).

use crate::pac;
use pac::clocks::vals::*;

/// Peripheral clock sources.
#[repr(u8)]
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum PeriClkSrc {
    /// SYS.
    Sys = ClkPeriCtrlAuxsrc::ClkSys as _,
    /// PLL SYS.
    PllSys = ClkPeriCtrlAuxsrc::ClksrcPllSys as _,
    /// PLL USB.
    PllUsb = ClkPeriCtrlAuxsrc::ClksrcPllUsb as _,
    /// ROSC.
    Rosc = ClkPeriCtrlAuxsrc::RoscClksrcPh as _,
    /// XOSC.
    Xosc = ClkPeriCtrlAuxsrc::XoscClksrc as _,
}

/// Reference clock config.
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct RefClkConfig {
    /// Reference clock source.
    pub src: RefClkSrc,
    /// Reference clock divider.
    pub div: u8,
}

/// Reference clock source.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum RefClkSrc {
    /// XOSC.
    Xosc,
    /// ROSC.
    Rosc,
    /// PLL USB.
    PllUsb,
}

/// SYS clock source.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum SysClkSrc {
    /// REF.
    Ref,
    /// PLL SYS.
    PllSys,
    /// PLL USB.
    PllUsb,
    /// ROSC.
    Rosc,
    /// XOSC.
    Xosc,
}

/// SYS clock config.
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct SysClkConfig {
    /// SYS clock source.
    pub src: SysClkSrc,
    /// SYS clock integer divider.
    pub div_int: u16,
    /// SYS clock fraction.
    pub div_frac: u16,
}

/// USB clock source.
#[repr(u8)]
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum UsbClkSrc {
    /// PLL USB.
    PllUsb = ClkUsbCtrlAuxsrc::ClksrcPllUsb as _,
    /// PLL SYS.
    PllSys = ClkUsbCtrlAuxsrc::ClksrcPllSys as _,
    /// ROSC.
    Rosc = ClkUsbCtrlAuxsrc::RoscClksrcPh as _,
    /// XOSC.
    Xosc = ClkUsbCtrlAuxsrc::XoscClksrc as _,
}

/// USB clock config.
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct UsbClkConfig {
    /// USB clock source.
    pub src: UsbClkSrc,
    /// USB clock divider.
    pub div: u8,
    /// USB clock phase.
    pub phase: u8,
}

/// ADC clock source.
#[repr(u8)]
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum AdcClkSrc {
    /// PLL USB.
    PllUsb = ClkAdcCtrlAuxsrc::ClksrcPllUsb as _,
    /// PLL SYS.
    PllSys = ClkAdcCtrlAuxsrc::ClksrcPllSys as _,
    /// ROSC.
    Rosc = ClkAdcCtrlAuxsrc::RoscClksrcPh as _,
    /// XOSC.
    Xosc = ClkAdcCtrlAuxsrc::XoscClksrc as _,
}

/// ADC clock config.
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct AdcClkConfig {
    /// ADC clock source.
    pub src: AdcClkSrc,
    /// ADC clock divider.
    pub div: u8,
    /// ADC clock phase.
    pub phase: u8,
}

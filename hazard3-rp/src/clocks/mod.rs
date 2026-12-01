//! # Clock configuration for RP235x microcontrollers.
//!
//! # Clock Configuration API
//!
//! This module provides both high-level convenience functions and low-level manual
//! configuration options for the RP235x clock system.
//!
//! ## High-Level Convenience Functions
//!
//! For most users, these functions provide an easy way to configure clocks:
//!
//! - `ClockConfig::system_freq(150_000_000)` - Set system clock to a specific frequency
//! - `ClockConfig::crystal(12_000_000)` - Default configuration with 12MHz crystal giving 150MHz system clock
//!
//! ## Manual Configuration
//!
//! For advanced users who need precise control:
//!
//! ```rust,ignore
//! // Start with default configuration and customize it
//! let mut config = ClockConfig::default();
//!
//! // Set custom PLL parameters
//! config.xosc = Some(XoscConfig {
//!     hz: 12_000_000,
//!     sys_pll: Some(PllConfig {
//!         refdiv: 1,
//!         fbdiv: 200,
//!         post_div1: 5,
//!         post_div2: 2,
//!     }),
//!     // ... other fields
//! });
//!
//! // Set voltage for overclocking
//! config.core_voltage = CoreVoltage::V1_15;
//! ```
//!
//! ## Examples
//!
//! ### Standard 150MHz configuration
//! ```rust,ignore
//! let config = ClockConfig::crystal(12_000_000);
//! ```
//!
//! Or using the default configuration:
//! ```rust,ignore
//! let config = ClockConfig::default();
//! ```
//!
//! ### Overclock to 200MHz
//! ```rust,ignore
//! let config = ClockConfig::system_freq(200_000_000);
//! ```
//!
//! ### Manual configuration for advanced scenarios
//! ```rust,ignore
//! use hazard3_rp::clocks::{ClockConfig, XoscConfig, PllConfig, CoreVoltage};
//!
//! // Start with defaults and customize
//! let mut config = ClockConfig::default();
//! config.core_voltage = CoreVoltage::V1_15;
//! // Set other parameters as needed...
//! ```
//!
//! ## Module layout
//!
//! - `config`: [`ClockConfig`] and its presets
//! - `sources`: clock source enums and per-clock configs (ref, sys, peri, usb, adc)
//! - `osc`: ROSC / XOSC configuration
//! - `pll`: PLL configuration and parameter search
//! - `voltage`: core voltage regulator
//! - `setup`: the boot-time `init` sequence
//! - `state`: frequencies of the running clocks
//! - `pins`: GPIN / GPOUT clock pins
//! - `rng`: ROSC based random number generator
//!
//! GPIN as a clock source is not supported at boot (the pins are not safe to use during
//! the boot `init()` call). It can be added once runtime clock reconfiguration exists.

mod config;
mod osc;
mod pins;
mod pll;
mod rng;
mod setup;
mod sources;
mod state;
mod voltage;

pub use config::ClockConfig;
pub use osc::{RoscConfig, RoscRange, XoscConfig};
pub use pins::{Gpin, GpinPin, Gpout, GpoutPin, GpoutSrc};
pub use pll::PllConfig;
pub use rng::RoscRng;
pub(crate) use setup::init;
pub use sources::{
    AdcClkConfig, AdcClkSrc, PeriClkSrc, RefClkConfig, RefClkSrc, SysClkConfig, SysClkSrc, UsbClkConfig, UsbClkSrc,
};
pub use state::{
    clk_adc_freq, clk_peri_freq, clk_ref_freq, clk_sys_freq, clk_usb_freq, pll_sys_freq, pll_usb_freq, rosc_freq,
    xosc_freq,
};
#[cfg(feature = "_rp235x")]
pub use voltage::CoreVoltage;
pub use voltage::core_voltage;

/// Clock error types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ClockError {
    /// PLL failed to lock within the timeout period.
    PllLockTimedOut,
    /// Could not find valid PLL parameters for system clock.
    InvalidPllParameters,
    /// Reading the core voltage failed due to an unexpected value in the register.
    UnexpectedCoreVoltageRead,
}

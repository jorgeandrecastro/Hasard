//! Clock and peripheral reset support for ESP32-C3.

use crate::pac;

/// The ESP32-C3 ROM and bootloader remain responsible for the initial clock
/// setup until a validated clock configuration is implemented.
pub fn init() {}

pub fn gpio() -> pac::GPIO {
    unsafe { pac::GPIO::steal() }
}

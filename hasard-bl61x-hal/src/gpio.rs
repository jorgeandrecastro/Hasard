//! GPIO driver for the BL616 (software-controlled pins).
//!
//! Only push-pull outputs are implemented for now: enough to drive chip
//! select, data/command, reset or backlight lines of external chips. The
//! pad configuration registers are accessed by address because the PAC
//! exposes one distinct type per pin while the hardware layout is a
//! contiguous array (`gpio_cfg0` at GLB + 0x8c4, one 32-bit register per
//! pad, SDK layout).

use core::convert::Infallible;

use embedded_hal::digital::{ErrorType, OutputPin};

/// GLB base plus the `gpio_cfg0` offset.
const GPIO_CFG_BASE: usize = 0x2000_08C4;
/// Highest pad index with a `gpio_cfg` register on BL616.
const MAX_PIN: u8 = 45;

// Bit positions inside a `gpio_cfgN` register (PAC field offsets).
const IE: u32 = 1 << 0;
const SMT: u32 = 1 << 1;
const DRV_SHIFT: u32 = 2;
const OE: u32 = 1 << 6;
const FUNC_SHIFT: u32 = 8;
const INT_MASK: u32 = 1 << 22;
const O: u32 = 1 << 24;
const I: u32 = 1 << 28;
const MODE_SHIFT: u32 = 30;
/// `func_sel` value that makes a pad a software-controlled GPIO.
const FUNC_GPIO: u32 = 11;

fn read_cfg(pin: u8) -> u32 {
    // SAFETY: `gpio_cfgN` is a 32-bit MMIO register at a fixed offset.
    unsafe { core::ptr::read_volatile((GPIO_CFG_BASE + pin as usize * 4) as *const u32) }
}

fn write_cfg(pin: u8, value: u32) {
    // SAFETY: same register, volatile write.
    unsafe { core::ptr::write_volatile((GPIO_CFG_BASE + pin as usize * 4) as *mut u32, value) }
}

/// Push-pull software GPIO output.
#[derive(Clone, Copy, Debug)]
pub struct Output {
    pin: u8,
}

impl Output {
    /// Configures `pin` as a push-pull output, initially `high`.
    ///
    /// # Panics
    ///
    /// Panics in debug builds if `pin` has no `gpio_cfg` register.
    pub fn new(pin: u8, high: bool) -> Self {
        configure_output(pin, high);
        Self { pin }
    }
}

/// Configures any pad as a software GPIO push-pull output.
pub(crate) fn configure_output(pin: u8, high: bool) {
    debug_assert!(pin <= MAX_PIN, "BL616 has pads 0..=45");
    let mut value = read_cfg(pin);
    value &= !(0x1F << FUNC_SHIFT);
    value |= FUNC_GPIO << FUNC_SHIFT;
    value &= !(0x3 << MODE_SHIFT); // mode 0: software GPIO
    value |= IE | SMT | INT_MASK | OE | (1 << DRV_SHIFT);
    if high {
        value |= O;
    } else {
        value &= !O;
    }
    write_cfg(pin, value);
}

/// Drives an output pad configured by [`configure_output`].
pub(crate) fn set_output(pin: u8, high: bool) {
    let value = read_cfg(pin);
    let value = if high { value | O } else { value & !O };
    write_cfg(pin, value);
}

/// Routes any pad to a peripheral function (`func_sel`, e.g. 1 = SPI0,
/// 5 = I2C0, 7 = UART, 11 = software GPIO) with the standard input/schmitt
/// /drive settings used by the other BL616 drivers.
pub(crate) fn configure_peripheral(pin: u8, func: u32) {
    debug_assert!(pin <= MAX_PIN, "BL616 has pads 0..=45");
    let mut value = read_cfg(pin);
    value &= !(0x1F << FUNC_SHIFT);
    value |= func << FUNC_SHIFT;
    value &= !(0x3 << MODE_SHIFT);
    value |= 1 << MODE_SHIFT; // mode 1: peripheral function
    value |= IE | SMT | INT_MASK | (1 << DRV_SHIFT);
    write_cfg(pin, value);
}

impl Output {
    /// Drives the pad high or low (inherent shortcut for the
    /// [`OutputPin`] methods).
    pub fn set_high(&mut self) {
        set_output(self.pin, true);
    }

    /// Drives the pad low.
    pub fn set_low(&mut self) {
        set_output(self.pin, false);
    }

    /// Reads back the pad input value (the pin level for a push-pull
    /// output, as the pad loops its drive back into the input register).
    pub fn read_back(&self) -> bool {
        read_cfg(self.pin) & I != 0
    }
}

impl ErrorType for Output {
    type Error = Infallible;
}

impl OutputPin for Output {
    fn set_low(&mut self) -> Result<(), Self::Error> {
        set_output(self.pin, false);
        Ok(())
    }

    fn set_high(&mut self) -> Result<(), Self::Error> {
        set_output(self.pin, true);
        Ok(())
    }
}

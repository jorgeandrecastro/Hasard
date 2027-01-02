//! Minimal GPIO for the BK7238: one config register per pin.
//!
//! The SDK programs pins by whole-register writes (`gpio_config` in
//! the SDK driver): output mode is `0x00` with the level in bit 1
//! (`GCFG_OUTPUT`), second-function pull-up mode is `0x78`. Pin
//! function selection lives in `FUNC_CFG` (pins 0-15, 2 bits/pin),
//! `FUNC_CFG_2` (pins 16-31) and `FUNC_CFG_3` (pins 32-39).
//!
//! Board routing covered here (NiceMCU XH-WB3S):
//! - I2C2: P24 = SCL (function value 3), P26 = SDA (function value 2),
//!   selected by `I2C_IO_SEL` in `EXTRAL_INT_CFG` (SDK
//!   `gpio_i2c_select_io`, BK7238 branch).
//! - UART2 (logs): P0 = TX, P1 = RX, SDK `PERIAL_MODE_1` (value 0).
//! - LED: P6 as a plain output (board LED wiring is inverted on some
//!   revisions; the application decides the polarity).

use core::convert::Infallible;

use embedded_hal::digital::{ErrorType, OutputPin};

use crate::pac::memory_map::GPIO_BASE;

/// Second-function pull-up config word (SDK `GMODE_SECOND_FUNC_PULL_UP`).
const CONFIG_SECOND_FUNC_PULL_UP: u32 = 0x78;
/// Output config word before the level bit is applied
/// (SDK `GMODE_OUTPUT`).
const CONFIG_OUTPUT: u32 = 0x00;
/// `GCFG_OUTPUT` bit position in a pin config register.
const OUTPUT_BIT: u32 = 1 << 1;
/// `I2C_IO_SEL` bit in `REG_GPIO_EXTRAL_INT_CFG` (offset 38 words).
const I2C_IO_SEL_BIT: u32 = 1 << 8;

fn pin_config_ptr(pin: u8) -> *mut u32 {
    // Pins 0-31 are contiguous from the base; pins >= 32 live at word
    // offset 48 (SDK REG_GPIO_X_CONGFIG_ADDR for this family).
    let word = if pin < 32 { pin as usize } else { (pin as usize) + 0x10 };
    (GPIO_BASE + 4 * word) as *mut u32
}

fn func_cfg_ptr(pin: u8) -> (*mut u32, u32) {
    let (word, shift) = if pin < 16 {
        (32usize, pin as u32 * 2)
    } else if pin < 32 {
        (46usize, (pin as u32 - 16) * 2)
    } else {
        (47usize, (pin as u32 - 32) * 2)
    };
    ((GPIO_BASE + 4 * word) as *mut u32, shift)
}

fn write_pin_config(pin: u8, value: u32) {
    unsafe { core::ptr::write_volatile(pin_config_ptr(pin), value) }
}

fn modify_pin_config(pin: u8, f: impl Fn(u32) -> u32) {
    unsafe {
        let p = pin_config_ptr(pin);
        core::ptr::write_volatile(p, f(core::ptr::read_volatile(p)));
    }
}

fn set_second_function(pin: u8, func: u32) {
    let (ptr, shift) = func_cfg_ptr(pin);
    unsafe {
        let v = core::ptr::read_volatile(ptr);
        core::ptr::write_volatile(ptr, (v & !(0x3 << shift)) | ((func & 0x3) << shift));
    }
    write_pin_config(pin, CONFIG_SECOND_FUNC_PULL_UP);
}

/// Route the I2C2 peripheral to P24/P26 (`I2C_IO_SEL` set).
pub fn select_i2c2_pins() {
    let ptr = (GPIO_BASE + 4 * 38) as *mut u32;
    unsafe {
        let v = core::ptr::read_volatile(ptr);
        core::ptr::write_volatile(ptr, v | I2C_IO_SEL_BIT);
    }
}

/// GPIO interrupt trigger mode (BK72xx GPIO INTLV encoding, 2 bits/pin).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum IrqMode {
    LowLevel = 0,
    HighLevel = 1,
    RisingEdge = 2,
    FallingEdge = 3,
}

fn gpio_regs() -> crate::pac::Gpio {
    unsafe { crate::pac::Gpio::steal() }
}

fn irq_word(pin: u8) -> (bool, u32) {
    (pin >= 32, 1u32 << (pin % 32))
}

fn set_irq_level(pin: u8, mode: IrqMode) {
    let gpio = gpio_regs();
    let shift = ((pin % 16) as u32) * 2;
    let mask = 0x3u32 << shift;
    let val = (mode as u32) << shift;
    match pin {
        0..=15 => { gpio.gpio_intlv0().modify(|r, w| unsafe { w.bits((r.bits() & !mask) | val) }); }
        16..=31 => { gpio.gpio_intlv1().modify(|r, w| unsafe { w.bits((r.bits() & !mask) | val) }); }
        _ => { gpio.gpio_intlv3().modify(|r, w| unsafe { w.bits((r.bits() & !mask) | val) }); }
    }
}

/// Enable GPIO IRQ for `pin` with `mode`. Does not unmask ICU IRQ line.
pub fn enable_irq(pin: u8, mode: IrqMode) {
    let gpio = gpio_regs();
    let (hi, bit) = irq_word(pin);
    set_irq_level(pin, mode);
    clear_irq(pin);
    if hi {
        gpio.gpio_inten2().modify(|r, w| unsafe { w.bits(r.bits() | bit) });
    } else {
        gpio.gpio_inten().modify(|r, w| unsafe { w.bits(r.bits() | bit) });
    }
}

/// Disable GPIO IRQ for `pin`.
pub fn disable_irq(pin: u8) {
    let gpio = gpio_regs();
    let (hi, bit) = irq_word(pin);
    if hi {
        gpio.gpio_inten2().modify(|r, w| unsafe { w.bits(r.bits() & !bit) });
    } else {
        gpio.gpio_inten().modify(|r, w| unsafe { w.bits(r.bits() & !bit) });
    }
}

/// Clear pending GPIO IRQ status for `pin` (W1C).
pub fn clear_irq(pin: u8) {
    let gpio = gpio_regs();
    let (hi, bit) = irq_word(pin);
    if hi {
        gpio.gpio_intsta2().write(|w| unsafe { w.bits(bit) });
    } else {
        gpio.gpio_intsta().write(|w| unsafe { w.bits(bit) });
    }
}

/// Read GPIO IRQ pending status bit for `pin`.
pub fn irq_pending(pin: u8) -> bool {
    let gpio = gpio_regs();
    let (hi, bit) = irq_word(pin);
    let v = if hi { gpio.gpio_intsta2().read().bits() } else { gpio.gpio_intsta().read().bits() };
    v & bit != 0
}

/// Read raw GPIO IRQ pending status registers.
pub fn irq_pending_raw() -> (u32, u32) {
    let gpio = gpio_regs();
    (gpio.gpio_intsta().read().bits(), gpio.gpio_intsta2().read().bits())
}

/// A GPIO pin. The const parameter is the BK7238 pin number (P<n>).
pub struct Pin<const N: u8>;

impl<const N: u8> Pin<N> {
    pub const fn new() -> Self {
        Pin
    }

    /// Plain output with the given initial level (SDK `GMODE_OUTPUT`
    /// + `gpio_output` level bit).
    pub fn into_output(self, level: bool) -> Self {
        write_pin_config(N, CONFIG_OUTPUT);
        if level {
            modify_pin_config(N, |v| v | OUTPUT_BIT);
        }
        self
    }

    pub fn set_high(&mut self) {
        modify_pin_config(N, |v| v | OUTPUT_BIT);
    }

    pub fn set_low(&mut self) {
        modify_pin_config(N, |v| v & !OUTPUT_BIT);
    }

    /// I2C2 SCL on P24 (SDK `PERIAL_MODE_4`, value 3, pull-up, IO select).
    pub fn into_i2c2_scl(self) -> Self {
        set_second_function(N, 3);
        select_i2c2_pins();
        self
    }

    /// I2C2 SDA on P26 (SDK `PERIAL_MODE_3`, value 2, pull-up, IO select).
    pub fn into_i2c2_sda(self) -> Self {
        set_second_function(N, 2);
        select_i2c2_pins();
        self
    }

    /// UART2 TX on P0 (SDK `PERIAL_MODE_1`, value 0, pull-up).
    pub fn into_uart2_tx(self) -> Self {
        set_second_function(N, 0);
        self
    }

    /// UART2 RX on P1 (SDK `PERIAL_MODE_1`, value 0, pull-up).
    pub fn into_uart2_rx(self) -> Self {
        set_second_function(N, 0);
        self
    }

    /// UART1 TX on P11 (SDK `PERIAL_MODE_1`, value 0, pull-up).
    pub fn into_uart1_tx(self) -> Self {
        set_second_function(N, 0);
        self
    }

    /// UART1 RX on P10 (SDK `PERIAL_MODE_1`, value 0, pull-up).
    pub fn into_uart1_rx(self) -> Self {
        set_second_function(N, 0);
        self
    }

    /// Select a peripheral second function (func bits 0..=3, BK7238 FUNC_CFG).
    pub fn into_function(self, func: u32) -> Self {
        set_second_function(N, func);
        self
    }

    /// Configure pin as GPIO input (function disabled, input enabled).
    pub fn into_input(self) -> Self {
        // input enable + input monitor; output/function disabled.
        write_pin_config(N, (1 << 2) | (1 << 7));
        self
    }

    /// Configure pin as GPIO input with pull-up.
    pub fn into_input_pullup(self) -> Self {
        // input enable + pull enable + pull mode up + monitor.
        write_pin_config(N, (1 << 2) | (1 << 4) | (1 << 5) | (1 << 7));
        self
    }

    /// Configure pin as GPIO input with pull-down.
    pub fn into_input_pulldown(self) -> Self {
        // input enable + pull enable (pull mode 0 = down) + monitor.
        write_pin_config(N, (1 << 2) | (1 << 5) | (1 << 7));
        self
    }

    /// Read current input level.
    pub fn is_high(&self) -> bool {
        unsafe { (core::ptr::read_volatile(pin_config_ptr(N)) & 1) != 0 }
    }

    /// Read current input level.
    pub fn is_low(&self) -> bool {
        !self.is_high()
    }

    /// Configure pin for analog/ADC use (digital input/output/function disabled).
    pub fn into_analog(self) -> Self {
        write_pin_config(N, 0);
        self
    }

}

impl<const N: u8> ErrorType for Pin<N> {
    type Error = Infallible;
}

impl<const N: u8> OutputPin for Pin<N> {
    fn set_low(&mut self) -> Result<(), Infallible> {
        Pin::set_low(self);
        Ok(())
    }

    fn set_high(&mut self) -> Result<(), Infallible> {
        Pin::set_high(self);
        Ok(())
    }
}

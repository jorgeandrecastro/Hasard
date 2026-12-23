//! GPIO driver for the GD32VW553 (ports A, B and C).
//!
//! Pins are zero-sized typed handles created from a [`Pin`], then converted
//! to [`Input`], [`Output`] or [`Alternate`] (alternate function, for
//! peripheral pins such as UART TX/RX). Converting a pin enables its port
//! clock in RCU and programs the mode/pull/output-speed registers.
//!
//! Pin modes follow the GD32VW55x SPL `GPIO_CTLx` encoding: `00` input,
//! `01` general-purpose output, `10` alternate function. Pull encoding in
//! `GPIO_PUDx`: `00` none, `01` pull-up, `10` pull-down. Output data is
//! driven through the `GPIO_BOP` set/clear bits.

use core::convert::Infallible;

use embedded_hal::digital::{ErrorType, InputPin, OutputPin};

use crate::pac;

/// Port A identifier.
pub const PORT_A: u8 = 0;
/// Port B identifier.
pub const PORT_B: u8 = 1;
/// Port C identifier.
pub const PORT_C: u8 = 2;

const MODE_INPUT: u32 = 0b00;
const MODE_OUTPUT: u32 = 0b01;
const MODE_ALTERNATE: u32 = 0b10;

/// Input pull resistor configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Pull {
    /// No pull resistor.
    None,
    /// Pull-up resistor.
    Up,
    /// Pull-down resistor.
    Down,
}

impl Pull {
    fn bits(self) -> u32 {
        match self {
            Pull::None => 0b00,
            Pull::Up => 0b01,
            Pull::Down => 0b10,
        }
    }
}

/// An unconfigured GPIO pin. `PORT` is [`PORT_A`], [`PORT_B`] or [`PORT_C`].
#[derive(Clone, Copy, Debug)]
pub struct Pin<const PORT: u8, const N: u8>;

/// A GPIO pin configured as an input.
#[derive(Clone, Copy, Debug)]
pub struct Input<const PORT: u8, const N: u8>;

/// A GPIO pin configured as a push-pull output.
#[derive(Clone, Copy, Debug)]
pub struct Output<const PORT: u8, const N: u8>;

/// A GPIO pin routed to a peripheral alternate function.
#[derive(Clone, Copy, Debug)]
pub struct Alternate<const PORT: u8, const N: u8>;

fn regs<const PORT: u8>() -> &'static pac::gpioa::RegisterBlock {
    let base = match PORT {
        PORT_A => pac::memory_map::GPIOA_BASE,
        PORT_B => pac::memory_map::GPIOB_BASE,
        PORT_C => pac::memory_map::GPIOC_BASE,
        _ => panic!("invalid GPIO port"),
    };
    // SAFETY: the GPIO register block is a fixed-layout MMIO block of
    // 32-bit registers at `base`.
    unsafe { &*(base as *const pac::gpioa::RegisterBlock) }
}

fn enable_clock<const PORT: u8>() {
    // SAFETY: the RCU register block is a fixed-layout MMIO block at RCU_BASE.
    let rcu = unsafe { &*(pac::memory_map::RCU_BASE as *const pac::rcu::RegisterBlock) };
    match PORT {
        PORT_A => {
            rcu.ahb1en().modify(|_r, w| w.paen().set_bit());
        }
        PORT_B => {
            rcu.ahb1en().modify(|_r, w| w.pben().set_bit());
        }
        PORT_C => {
            rcu.ahb1en().modify(|_r, w| w.pcen().set_bit());
        }
        _ => panic!("invalid GPIO port"),
    }
}

fn set_mode<const PORT: u8>(n: u8, mode: u32) {
    let reg = regs::<PORT>().ctl();
    let shift = 2 * u32::from(n);
    let mut v = reg.read().bits();
    v &= !(0b11 << shift);
    v |= mode << shift;
    reg.write(|w| unsafe { w.bits(v) });
}

fn set_pull<const PORT: u8>(n: u8, pull: Pull) {
    let reg = regs::<PORT>().pud();
    let shift = 2 * u32::from(n);
    let mut v = reg.read().bits();
    v &= !(0b11 << shift);
    v |= pull.bits() << shift;
    reg.write(|w| unsafe { w.bits(v) });
}

fn set_output_speed<const PORT: u8>(n: u8, speed: u32) {
    let reg = regs::<PORT>().ospd();
    let shift = 2 * u32::from(n);
    let mut v = reg.read().bits();
    v &= !(0b11 << shift);
    v |= speed << shift;
    reg.write(|w| unsafe { w.bits(v) });
}

fn set_afsel<const PORT: u8>(n: u8, af: u8) {
    let shift = 4 * u32::from(n % 8);
    if n < 8 {
        let reg = regs::<PORT>().afsel0();
        let mut v = reg.read().bits();
        v &= !(0xF << shift);
        v |= (u32::from(af) & 0xF) << shift;
        reg.write(|w| unsafe { w.bits(v) });
    } else {
        let reg = regs::<PORT>().afsel1();
        let mut v = reg.read().bits();
        v &= !(0xF << shift);
        v |= (u32::from(af) & 0xF) << shift;
        reg.write(|w| unsafe { w.bits(v) });
    }
}

fn set_open_drain<const PORT: u8>(n: u8) {
    let reg = regs::<PORT>().omode();
    let mut v = reg.read().bits();
    v |= 1u32 << n;
    reg.write(|w| unsafe { w.bits(v) });
}

fn write_bop<const PORT: u8>(n: u8, high: bool) {
    // BOP bits 0..15 set the output, bits 16..31 clear it (SPL layout).
    let bits = if high { 1u32 << n } else { 1u32 << (n + 16) };
    regs::<PORT>().bop().write(|w| unsafe { w.bits(bits) });
}

impl<const PORT: u8, const N: u8> Pin<PORT, N> {
    /// Creates an unconfigured pin handle (no register is touched yet).
    pub const fn new() -> Self {
        Self
    }

    /// Configures the pin as an input with the given pull.
    pub fn into_input(self, pull: Pull) -> Input<PORT, N> {
        enable_clock::<PORT>();
        set_mode::<PORT>(N, MODE_INPUT);
        set_pull::<PORT>(N, pull);
        Input
    }

    /// Configures the pin as a push-pull output, initially `high` or low.
    pub fn into_output(self, high: bool) -> Output<PORT, N> {
        enable_clock::<PORT>();
        set_mode::<PORT>(N, MODE_OUTPUT);
        write_bop::<PORT>(N, high);
        Output
    }

    /// Routes the pin to alternate function `af` (0..=15, e.g. 7 for
    /// UART1 TX on PB15) at the maximum output speed encoding.
    pub fn into_alternate_function(self, af: u8) -> Alternate<PORT, N> {
        enable_clock::<PORT>();
        set_mode::<PORT>(N, MODE_ALTERNATE);
        set_afsel::<PORT>(N, af);
        set_output_speed::<PORT>(N, 0b11);
        Alternate
    }

    /// Routes the pin to alternate function `af` in open-drain mode with
    /// the internal pull-up enabled (I2C SCL/SDA usage, e.g. I2C0 on
    /// PA2/PA3 AF4). External pull-ups are still recommended.
    pub fn into_alternate_function_open_drain(self, af: u8) -> Alternate<PORT, N> {
        enable_clock::<PORT>();
        set_mode::<PORT>(N, MODE_ALTERNATE);
        set_afsel::<PORT>(N, af);
        set_output_speed::<PORT>(N, 0b11);
        set_open_drain::<PORT>(N);
        set_pull::<PORT>(N, Pull::Up);
        Alternate
    }
}

impl<const PORT: u8, const N: u8> Default for Pin<PORT, N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const PORT: u8, const N: u8> ErrorType for Output<PORT, N> {
    type Error = Infallible;
}

impl<const PORT: u8, const N: u8> OutputPin for Output<PORT, N> {
    fn set_high(&mut self) -> Result<(), Self::Error> {
        write_bop::<PORT>(N, true);
        Ok(())
    }

    fn set_low(&mut self) -> Result<(), Self::Error> {
        write_bop::<PORT>(N, false);
        Ok(())
    }
}

impl<const PORT: u8, const N: u8> ErrorType for Input<PORT, N> {
    type Error = Infallible;
}

impl<const PORT: u8, const N: u8> InputPin for Input<PORT, N> {
    fn is_high(&mut self) -> Result<bool, Self::Error> {
        Ok(self.is_high_raw())
    }

    fn is_low(&mut self) -> Result<bool, Self::Error> {
        Ok(!self.is_high_raw())
    }
}

impl<const PORT: u8, const N: u8> Input<PORT, N> {
    fn is_high_raw(&self) -> bool {
        let v = regs::<PORT>().istat().read().bits();
        (v >> N) & 1 == 1
    }
}

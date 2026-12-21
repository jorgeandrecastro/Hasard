//! Minimal GPIO support for CH32V203.

use core::convert::Infallible;
use core::marker::PhantomData;

use embedded_hal::digital::{ErrorType, InputPin, OutputPin};

use crate::pac::gpio::Gpio;
use crate::pac::gpio::vals::{Cnf, Mode as PacMode};
use crate::pac::{GPIOA, GPIOB, GPIOC, GPIOD};

/// CNF = 0b11 in output mode: alternate function, open-drain.
/// Built from the raw bits so it does not depend on the PAC's variant name.
const CNF_AF_OPEN_DRAIN: Cnf = Cnf::from_bits(0b11);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Level {
    Low,
    High,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Speed {
    /// 10 MHz maximum output speed.
    Mhz10,
    /// 2 MHz maximum output speed.
    Mhz2,
    /// 50 MHz maximum output speed.
    Mhz50,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pull {
    None,
    Up,
    Down,
}

#[derive(Clone, Copy, Debug)]
pub enum Mode {
    Input(Pull),
    /// General-purpose push-pull output.
    Output(Speed),
    /// General-purpose open-drain output.
    OutputOpenDrain(Speed),
    /// Alternate function, open-drain (I2C).
    AlternateOpenDrain(Speed),
    /// Alternate function, push-pull (USART TX).
    AlternatePushPull(Speed),
    /// Analog input (ADC).
    Analog,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Port {
    A,
    B,
    C,
    D,
}

fn pac_speed(speed: Speed) -> PacMode {
    match speed {
        Speed::Mhz10 => PacMode::OUTPUT_10MHZ,
        Speed::Mhz2 => PacMode::OUTPUT_2MHZ,
        Speed::Mhz50 => PacMode::OUTPUT_50MHZ,
    }
}

/// A CH32V203 GPIO pin.
pub struct Pin<const PORT: u8, const NUMBER: u8> {
    _private: PhantomData<()>,
}

impl<const PORT: u8, const NUMBER: u8> Pin<PORT, NUMBER> {
    fn gpio() -> Gpio {
        match PORT {
            0 => GPIOA,
            1 => GPIOB,
            2 => GPIOC,
            3 => GPIOD,
            _ => panic!("unsupported GPIO port"),
        }
    }

    pub fn new() -> Self {
        match PORT {
            0 => crate::rcc::enable_gpioa(),
            1 => crate::rcc::enable_gpiob(),
            2 => crate::rcc::enable_gpioc(),
            3 => crate::rcc::enable_gpiod(),
            _ => panic!("unsupported GPIO port"),
        }
        assert!(NUMBER < 16, "GPIO pin number must be less than 16");
        Self { _private: PhantomData }
    }

    pub fn configure(&mut self, mode: Mode) {
        let gpio = Self::gpio();
        let (pac_mode, cnf) = match mode {
            Mode::Output(s) => (pac_speed(s), Cnf::ANALOG_IN__PUSH_PULL_OUT),
            Mode::OutputOpenDrain(s) => (pac_speed(s), Cnf::FLOATING_IN__OPEN_DRAIN_OUT),
            Mode::AlternateOpenDrain(s) => (pac_speed(s), CNF_AF_OPEN_DRAIN),
            Mode::AlternatePushPull(s) => (pac_speed(s), Cnf::PULL_IN__AF_PUSH_PULL_OUT),
            Mode::Input(Pull::None) => (PacMode::INPUT, Cnf::FLOATING_IN__OPEN_DRAIN_OUT),
            Mode::Input(Pull::Up) => (PacMode::INPUT, Cnf::PULL_IN__AF_PUSH_PULL_OUT),
            Mode::Input(Pull::Down) => (PacMode::INPUT, Cnf::PULL_IN__AF_PUSH_PULL_OUT),
            Mode::Analog => (PacMode::INPUT, Cnf::ANALOG_IN__PUSH_PULL_OUT),
        };

        if NUMBER < 8 {
            gpio.cfglr().modify(|v| {
                v.set_mode(NUMBER as usize, pac_mode);
                v.set_cnf(NUMBER as usize, cnf);
            });
        } else {
            gpio.cfghr().modify(|v| {
                v.set_mode((NUMBER - 8) as usize, pac_mode);
                v.set_cnf((NUMBER - 8) as usize, cnf);
            });
        }

        match mode {
            Mode::Input(Pull::Up) => gpio.outdr().modify(|v| v.set_odr(NUMBER as usize, true)),
            Mode::Input(Pull::Down) => gpio.outdr().modify(|v| v.set_odr(NUMBER as usize, false)),
            _ => {}
        }
    }

    pub fn set_high(&mut self) {
        let gpio = Self::gpio();
        gpio.bshr().write(|v| v.set_bs(NUMBER as usize, true));
    }

    pub fn set_low(&mut self) {
        let gpio = Self::gpio();
        gpio.bcr().write(|v| v.set_br(NUMBER as usize, true));
    }

    pub fn set_level(&mut self, level: Level) {
        match level {
            Level::Low => self.set_low(),
            Level::High => self.set_high(),
        }
    }

    pub fn is_high(&mut self) -> bool {
        Self::gpio().indr().read().idr(NUMBER as usize)
    }

    pub fn is_low(&mut self) -> bool {
        !self.is_high()
    }
}

pub type PA0 = Pin<0, 0>;
pub type PA1 = Pin<0, 1>;
pub type PA5 = Pin<0, 5>;
pub type PA6 = Pin<0, 6>;
pub type PA7 = Pin<0, 7>;
pub type PA9 = Pin<0, 9>;
pub type PA10 = Pin<0, 10>;
pub type PA13 = Pin<0, 13>;
pub type PA15 = Pin<0, 15>;

pub type PB6 = Pin<1, 6>;
pub type PB7 = Pin<1, 7>;
pub type PB8 = Pin<1, 8>;
pub type PB9 = Pin<1, 9>;
pub type PB10 = Pin<1, 10>;
pub type PB11 = Pin<1, 11>;

pub type PB13 = Pin<1, 13>;
pub type PB14 = Pin<1, 14>;
pub type PB15 = Pin<1, 15>;

pub type PC13 = Pin<2, 13>;

impl<const PORT: u8, const NUMBER: u8> ErrorType for Pin<PORT, NUMBER> {
    type Error = Infallible;
}

impl<const PORT: u8, const NUMBER: u8> OutputPin for Pin<PORT, NUMBER> {
    fn set_low(&mut self) -> Result<(), Infallible> {
        Pin::set_low(self);
        Ok(())
    }

    fn set_high(&mut self) -> Result<(), Infallible> {
        Pin::set_high(self);
        Ok(())
    }
}

impl<const PORT: u8, const NUMBER: u8> InputPin for Pin<PORT, NUMBER> {
    fn is_low(&mut self) -> Result<bool, Infallible> {
        Ok(Pin::is_low(self))
    }

    fn is_high(&mut self) -> Result<bool, Infallible> {
        Ok(Pin::is_high(self))
    }
}

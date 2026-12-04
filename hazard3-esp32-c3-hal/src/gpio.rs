//! Minimal GPIO support for ESP32-C3.

use core::marker::PhantomData;

use crate::pac;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Level {
    Low,
    High,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pull {
    None,
    Up,
    Down,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum DriveMode {
    PushPull,
    OpenDrain,
}

pub struct Pin<const NUMBER: u8> {
    _private: PhantomData<()>,
}

impl<const NUMBER: u8> Default for Pin<NUMBER> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const NUMBER: u8> Pin<NUMBER> {
    pub fn new() -> Self {
        assert!(NUMBER < 22, "ESP32-C3 exposes GPIO0 through GPIO21");
        Self { _private: PhantomData }
    }

    fn gpio() -> pac::GPIO {
        unsafe { pac::GPIO::steal() }
    }

    pub fn set_as_output(&mut self) {
        let gpio = Self::gpio();
        unsafe {
            gpio.enable_w1ts().write(|w| w.enable_w1ts().bits(1 << NUMBER));
        }
    }

    pub fn set_as_input(&mut self) {
        let gpio = Self::gpio();
        unsafe {
            gpio.enable_w1tc().write(|w| w.enable_w1tc().bits(1 << NUMBER));
        }
    }

    pub fn set_pull(&mut self, pull: Pull) {
        let io_mux = unsafe { pac::IO_MUX::steal() };
        io_mux.gpio(NUMBER as usize).modify(|_, w| {
            match pull {
                Pull::None => {
                    w.fun_wpu().clear_bit();
                    w.fun_wpd().clear_bit();
                }
                Pull::Up => {
                    w.fun_wpu().set_bit();
                    w.fun_wpd().clear_bit();
                }
                Pull::Down => {
                    w.fun_wpu().clear_bit();
                    w.fun_wpd().set_bit();
                }
            }
            w
        });
    }

    pub fn set_drive_mode(&mut self, mode: DriveMode) {
        let gpio = Self::gpio();
        gpio.pin(NUMBER as usize).modify(|_, w| match mode {
            DriveMode::PushPull => w.pad_driver().clear_bit(),
            DriveMode::OpenDrain => w.pad_driver().set_bit(),
        });
    }

    pub fn set_high(&mut self) {
        let gpio = Self::gpio();
        unsafe {
            gpio.out_w1ts().write(|w| w.out_w1ts().bits(1 << NUMBER));
        }
    }

    pub fn set_low(&mut self) {
        let gpio = Self::gpio();
        unsafe {
            gpio.out_w1tc().write(|w| w.out_w1tc().bits(1 << NUMBER));
        }
    }

    pub fn set_level(&mut self, level: Level) {
        match level {
            Level::Low => self.set_low(),
            Level::High => self.set_high(),
        }
    }

    pub fn is_high(&mut self) -> bool {
        let gpio = Self::gpio();
        gpio.in_().read().data_next().bits() & (1 << NUMBER) != 0
    }

    pub fn is_low(&mut self) -> bool {
        !self.is_high()
    }
}

pub type Gpio0 = Pin<0>;
pub type Gpio1 = Pin<1>;
pub type Gpio2 = Pin<2>;
pub type Gpio3 = Pin<3>;
pub type Gpio4 = Pin<4>;
pub type Gpio5 = Pin<5>;
pub type Gpio8 = Pin<8>;
pub type Gpio9 = Pin<9>;
pub type Gpio10 = Pin<10>;
pub type Gpio18 = Pin<18>;
pub type Gpio19 = Pin<19>;

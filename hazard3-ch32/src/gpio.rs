//! Minimal GPIO support for CH32V203.

use core::marker::PhantomData;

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
    Output(Speed),
}

const GPIOA_BASE: usize = 0x4001_0800;
const GPIOC_BASE: usize = 0x4001_1000;

struct GpioRegisters {
    cfglr: *mut u32,
    cfghr: *mut u32,
    indr: *mut u32,
    outdr: *mut u32,
    bshr: *mut u32,
    bcr: *mut u32,
}

impl GpioRegisters {
    const fn for_port(port: Port) -> Self {
        let base = match port {
            Port::A => GPIOA_BASE,
            Port::C => GPIOC_BASE,
        };
        Self {
            cfglr: (base + 0x00) as *mut u32,
            cfghr: (base + 0x04) as *mut u32,
            indr: (base + 0x08) as *mut u32,
            outdr: (base + 0x0c) as *mut u32,
            bshr: (base + 0x10) as *mut u32,
            bcr: (base + 0x14) as *mut u32,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Port {
    A,
    C,
}

/// A CH32V203 GPIO pin.
pub struct Pin<const PORT: u8, const NUMBER: u8> {
    _private: PhantomData<()>,
}

impl<const PORT: u8, const NUMBER: u8> Pin<PORT, NUMBER> {
    const fn port() -> Port {
        match PORT {
            0 => Port::A,
            2 => Port::C,
            _ => panic!("unsupported GPIO port"),
        }
    }

    pub fn new() -> Self {
        match PORT {
            0 => crate::rcc::enable_gpioa(),
            2 => crate::rcc::enable_gpioc(),
            _ => panic!("unsupported GPIO port"),
        }
        assert!(NUMBER < 16, "GPIO pin number must be less than 16");
        Self { _private: PhantomData }
    }

    pub fn configure(&mut self, mode: Mode) {
        let registers = GpioRegisters::for_port(Self::port());
        let shift = (NUMBER % 8) * 4;
        let mask = 0xfu32 << shift;
        let cnf_mode = match mode {
            Mode::Output(speed) => {
                let mode = match speed {
                    Speed::Mhz10 => 0b1,
                    Speed::Mhz2 => 0b10,
                    Speed::Mhz50 => 0b11,
                };
                mode << 0
            }
            Mode::Input(Pull::None) => 0b0100,
            Mode::Input(Pull::Up) => 0b1000,
            Mode::Input(Pull::Down) => 0b1000,
        };

        unsafe {
            let config = if NUMBER < 8 {
                core::ptr::read_volatile(registers.cfglr)
            } else {
                core::ptr::read_volatile(registers.cfghr)
            };
            let config = (config & !mask) | (cnf_mode << shift);
            if NUMBER < 8 {
                core::ptr::write_volatile(registers.cfglr, config);
            } else {
                core::ptr::write_volatile(registers.cfghr, config);
            }

            if let Mode::Input(Pull::Up) = mode {
                core::ptr::write_volatile(registers.outdr, 1 << NUMBER);
            } else if let Mode::Input(Pull::Down) = mode {
                core::ptr::write_volatile(registers.outdr, core::ptr::read_volatile(registers.outdr) & !(1 << NUMBER));
            }
        }
    }

    pub fn set_high(&mut self) {
        let registers = GpioRegisters::for_port(Self::port());
        unsafe { core::ptr::write_volatile(registers.bshr, 1 << NUMBER) };
    }

    pub fn set_low(&mut self) {
        let registers = GpioRegisters::for_port(Self::port());
        unsafe { core::ptr::write_volatile(registers.bcr, 1 << NUMBER) };
    }

    pub fn set_level(&mut self, level: Level) {
        match level {
            Level::Low => self.set_low(),
            Level::High => self.set_high(),
        }
    }

    pub fn is_high(&mut self) -> bool {
        let registers = GpioRegisters::for_port(Self::port());
        unsafe { core::ptr::read_volatile(registers.indr) & (1 << NUMBER) != 0 }
    }

    pub fn is_low(&mut self) -> bool {
        !self.is_high()
    }
}

pub type PA0 = Pin<0, 0>;
pub type PA1 = Pin<0, 1>;
pub type PA13 = Pin<0, 13>;
pub type PA15 = Pin<0, 15>;
pub type PC13 = Pin<2, 13>;

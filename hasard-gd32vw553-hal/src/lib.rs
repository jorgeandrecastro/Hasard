#![no_std]
#![doc = include_str!("../README.md")]

#[cfg(all(not(target_arch = "riscv32"), not(test)))]
compile_error!("hasard-gd32vw553-hal supports only RISC-V targets");

#[cfg(not(feature = "gd32vw553"))]
compile_error!("enable the `gd32vw553` feature");

pub use hasard_gd32vw553_pac as pac;

#[cfg(feature = "rt")]
pub use riscv_rt::entry;

#[cfg(feature = "_eclic")]
pub mod interrupt;

#[cfg(feature = "time-driver")]
pub mod time_driver;

pub mod adc;
pub mod delay;
pub mod gpio;
pub mod i2c;
pub mod spi;
pub mod timer;
pub mod trng;
pub mod uart;
pub mod wdg;

#[cfg(feature = "executor-thread")]
pub mod executor {
    pub use hasard_executor::*;
}
pub mod dma;

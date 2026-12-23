#![no_std]
#![allow(async_fn_in_trait)]
#![allow(unsafe_op_in_unsafe_fn)]
#![doc = include_str!("../README.md")]

#[cfg(not(target_arch = "riscv32"))]
compile_error!("hasard-ch32 supports only RISC-V targets");

#[cfg(not(feature = "ch32v203c8t6"))]
compile_error!("select the CH32V203C8T6 chip feature");

#[cfg(feature = "unstable-pac")]
pub use ch32_metapac as pac;
#[cfg(not(feature = "unstable-pac"))]
pub(crate) use ch32_metapac as pac;

#[cfg(feature = "rt")]
pub use riscv_rt::entry;

pub mod adc;
pub mod cpu;
pub mod crc;
pub mod dma;
pub mod exti;
pub mod gpio;
pub mod i2c;
pub mod input_capture;
pub mod interrupt;
pub mod iwdg;
pub mod pwm;
pub mod rcc;
pub mod spi;
pub mod time;
pub mod uart;

#[cfg(feature = "time-driver")]
pub mod time_driver;

#[cfg(feature = "executor-thread")]
pub mod executor {
    pub use hasard_executor::*;
}

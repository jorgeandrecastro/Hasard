#![no_std]
#![doc = include_str!("../README.md")]

#[cfg(all(not(target_arch = "riscv32"), not(test)))]
compile_error!("hazard3-bl61x-hal supports only RISC-V targets");

#[cfg(not(any(feature = "bl616", feature = "bl618")))]
compile_error!("select exactly one chip feature: `bl616` or `bl618`");

#[cfg(all(feature = "bl616", feature = "bl618"))]
compile_error!("features `bl616` and `bl618` are mutually exclusive");

pub use hazard3_bl61x_pac as pac;

#[cfg(feature = "rt")]
pub use riscv_rt::entry;

pub mod time;

#[cfg(feature = "bl616")]
pub mod i2c;

#[cfg(feature = "executor-thread")]
pub mod executor {
    pub use hazard3_executor::*;
}

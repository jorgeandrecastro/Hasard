#![no_std]
#![allow(async_fn_in_trait)]
#![allow(unsafe_op_in_unsafe_fn)]
#![doc = include_str!("../README.md")]

#[cfg(not(target_arch = "riscv32"))]
compile_error!("hazard3-ch32 supports only RISC-V targets");

#[cfg(not(feature = "ch32v203"))]
compile_error!("select exactly one CH32 chip feature");

pub use qingke;

#[cfg(feature = "rt")]
pub use qingke_rt::{entry, interrupt};

pub mod cpu;
pub mod gpio;
pub mod rcc;
pub mod time;

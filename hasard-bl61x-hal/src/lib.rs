#![no_std]
#![doc = include_str!("../README.md")]

#[cfg(all(not(target_arch = "riscv32"), not(test)))]
compile_error!("hasard-bl61x-hal supports only RISC-V targets");

#[cfg(not(any(feature = "bl616", feature = "bl618")))]
compile_error!("select exactly one chip feature: `bl616` or `bl618`");

#[cfg(all(feature = "bl616", feature = "bl618"))]
compile_error!("features `bl616` and `bl618` are mutually exclusive");

pub use hasard_bl61x_pac as pac;

#[cfg(feature = "rt")]
pub use riscv_rt::entry;

pub mod time;

#[cfg(feature = "_clic")]
pub mod interrupt;

#[cfg(feature = "time-driver")]
pub mod time_driver;

#[cfg(feature = "bl616")]
pub mod i2c;

#[cfg(feature = "bl616")]
pub mod delay;

#[cfg(feature = "bl616")]
pub mod gpio;

#[cfg(feature = "bl616")]
pub mod spi;

#[cfg(feature = "bl616")]
pub mod pwm;

#[cfg(feature = "bl616")]
pub mod adc;

#[cfg(feature = "bl616")]
pub mod uart;

#[cfg(feature = "bl616")]
pub mod wdg;

#[cfg(feature = "bl616")]
pub mod dma;

#[cfg(feature = "bl616")]
pub mod trng;

#[cfg(feature = "bl616")]
pub mod sha;

#[cfg(feature = "bl616")]
pub mod aes;

#[cfg(feature = "bl616")]
pub mod gmac;

#[cfg(feature = "bl616")]
pub mod gcm;

#[cfg(feature = "crypto")]
pub mod crypto_driver;



#[cfg(feature = "executor-thread")]
pub mod executor {
    pub use hasard_executor::*;
}

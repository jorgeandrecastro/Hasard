#![no_std]
#![allow(async_fn_in_trait)]
#![allow(unsafe_op_in_unsafe_fn)]
#![doc = include_str!("../README.md")]

#[cfg(not(target_arch = "riscv32"))]
compile_error!("hasard-esp32-c3-hal supports only RISC-V targets");

#[cfg(not(feature = "esp32c3"))]
compile_error!("select the esp32c3 feature");

#[cfg(feature = "unstable-pac")]
pub use hasard_esp32_c3_pac as pac;
#[cfg(not(feature = "unstable-pac"))]
pub(crate) mod pac {
    pub use hasard_esp32_c3_pac::{
        Aes as AES, ApbSaradc as APB_SARADC, Efuse as EFUSE, Gpio as GPIO, Hmac as HMAC,
        I2c0 as I2C0, IoMux as IO_MUX, Ledc as LEDC, Rng as RNG, Rsa as RSA, Sha as SHA,
        Spi2 as SPI2, System as SYSTEM, Systimer as SYSTIMER, Timg0 as TIMG0, Timg1 as TIMG1,
        Uart1 as UART1,
    };
}

pub mod adc;
pub mod aes;
pub mod cpu;
pub mod efuse;
pub mod gpio;
pub mod hmac;
pub mod i2c;
pub mod ledc;
pub mod rcc;
pub mod rng;
pub mod rsa;
pub mod sha;
pub mod spi;
pub mod systimer;
mod spi_clock;
pub mod time;
pub mod timer;
pub mod tsens;
pub mod uart;
pub mod wdt;

#[cfg(feature = "irq")]
pub mod interrupt;

#[cfg(feature = "time-driver")]
pub mod time_driver;

#[cfg(feature = "executor-thread")]
pub mod executor {
    pub use hasard_executor::*;
}

#[cfg(feature = "rt")]
pub use esp_riscv_rt::entry;

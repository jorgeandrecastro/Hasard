#![no_std]
#![no_main]

use embedded_hal_1::i2c::I2c;
use esp_backtrace as _;
use hazard3_esp32_c3_hal as hal;

#[hal::entry]
fn main() -> ! {
    let mut i2c = hal::i2c::I2c0::new(
        5,
        4,
        hal::i2c::Config { frequency: 100_000 },
    )
    .expect("I2C pin configuration is valid");

    loop {
        for address in 0x08..=0x77 {
            let _ = i2c.write(address, &[]);
        }
        hal::cpu::delay(16_000_000);
    }
}

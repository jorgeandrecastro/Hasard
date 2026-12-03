#![no_std]
#![no_main]

use esp_backtrace as _;
use hazard3_esp32_c3_hal as hal;

#[hal::entry]
fn main() -> ! {
    let mut led = hal::gpio::Pin::<8>::new();
    led.set_as_output();

    loop {
        led.set_high();
        hal::cpu::delay(8_000_000);
        led.set_low();
        hal::cpu::delay(8_000_000);
    }
}

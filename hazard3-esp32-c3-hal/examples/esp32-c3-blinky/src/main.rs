#![no_std]
#![no_main]

use esp_backtrace as _;
use hazard3_esp32_c3_hal as hal;

esp_bootloader_esp_idf::esp_app_desc!();

#[hal::entry]
fn main() -> ! {
    // Hypothèse initiale sur ESP32-C3 Mini : GPIO8 pilote souvent la LED intégrée.
    // La polarité (active-high vs active-low) reste à vérifier sur la carte.
    let mut led = hal::gpio::Pin::<8>::new();
    led.set_as_output();

    loop {
        led.set_high();
        hal::cpu::delay(8_000_000);
        led.set_low();
        hal::cpu::delay(8_000_000);
    }
}
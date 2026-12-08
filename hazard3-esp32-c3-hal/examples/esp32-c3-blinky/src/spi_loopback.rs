#![no_std]
#![no_main]

use embedded_hal::spi::SpiBus;
use esp_backtrace as _;
use esp_println::println;
esp_bootloader_esp_idf::esp_app_desc!();

use hazard3_esp32_c3_hal::spi::{Config, Mode, Spi2};

#[esp_riscv_rt::entry]
fn main() -> ! {
    let mut spi = Spi2::new(
        6, // SCLK
        7, // MOSI
        2, // MISO
        Config::new()
            .frequency(1_000_000)
            .mode(Mode::Mode0),
    )
    .expect("SPI initialization failed");

    let tx = [0x12, 0x34, 0x56, 0x78];
    let mut rx = [0u8; 4];

    spi.transfer(&mut rx, &tx)
        .expect("SPI transfer failed");

    println!("SPI frequency: {} Hz", spi.actual_frequency());
    println!("TX: {:02X?}", tx);
    println!("RX: {:02X?}", rx);

    loop {
        core::hint::spin_loop();
    }
}

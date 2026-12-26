//! RNG via hasard-crypto driver (ESP32-C3 hardware).

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_println::println;
use hasard_esp32_c3_hal as hal;

esp_bootloader_esp_idf::esp_app_desc!();

#[hasard_executor::main(entry = "esp_riscv_rt::entry")]
async fn main(_spawner: hasard_executor::Spawner) {
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    hal::time_driver::init();

    let mut a = [0u8; 16];
    let mut b = [0u8; 16];
    hasard_crypto::rng_fill_bytes(&mut a);
    hasard_crypto::rng_fill_bytes(&mut b);
    println!("a={:02x?}", a);
    println!("b={:02x?}", b);
    println!("diff={}", a != b);
    loop { hasard_time::Timer::after_millis(1000).await; }
}

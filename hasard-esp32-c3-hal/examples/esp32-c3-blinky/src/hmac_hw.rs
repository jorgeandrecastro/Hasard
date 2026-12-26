//! HMAC-SHA256 hardware accelerator demo (upstream, eFuse key).

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_println::println;
use hasard_esp32_c3_hal as hal;
use hasard_esp32_c3_hal::hmac;

esp_bootloader_esp_idf::esp_app_desc!();

#[hasard_executor::main(entry = "esp_riscv_rt::entry")]
async fn main(_spawner: hasard_executor::Spawner) {
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    hal::time_driver::init();

    let mut out = [0u8; 32];
    match hmac::hmac_sha256(4, b"Hello, HMAC!", &mut out) {
        Ok(()) => {
            let expected: [u8; 32] = [
                73, 88, 25, 121, 82, 235, 72, 177, 76, 111, 128, 69, 102, 253, 106, 80, 185, 107,
                173, 159, 174, 193, 29, 171, 129, 77, 213, 232, 24, 132, 57, 134,
            ];
            println!("hmac hw ok={}", out == expected);
        }
        Err(_e) => println!("hmac err"),
    }
    loop {
        hasard_time::Timer::after_millis(1000).await;
    }
}

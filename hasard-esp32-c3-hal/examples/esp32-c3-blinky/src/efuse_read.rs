//! eFuse read-only demo.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_println::println;
use hasard_esp32_c3_hal as hal;
use hasard_esp32_c3_hal::efuse;

esp_bootloader_esp_idf::esp_app_desc!();

#[hasard_executor::main(entry = "esp_riscv_rt::entry")]
async fn main(_spawner: hasard_executor::Spawner) {
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    hal::time_driver::init();

    let mac = efuse::mac_address();
    println!("mac={:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}", mac[0], mac[1], mac[2], mac[3], mac[4], mac[5]);
    println!("secure_boot={}", efuse::secure_boot_enabled());
    println!("kp0={} kp1={} kp2={} kp3={} kp4={} kp5={}",
        efuse::key_purpose(0), efuse::key_purpose(1), efuse::key_purpose(2),
        efuse::key_purpose(3), efuse::key_purpose(4), efuse::key_purpose(5));

    loop { hasard_time::Timer::after_millis(1000).await; }
}

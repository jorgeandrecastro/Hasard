//! MWDT demo (TIMG0).

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_println::println;
use hasard_esp32_c3_hal as hal;
use hasard_esp32_c3_hal::wdt;

esp_bootloader_esp_idf::esp_app_desc!();

#[hasard_executor::main(entry = "esp_riscv_rt::entry")]
async fn main(_spawner: hasard_executor::Spawner) {
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    hal::time_driver::init();

    wdt::disable_timg0();
    println!("wdt enabled before={}", wdt::timg0_enabled());
    wdt::enable_timg0(40000, 2_000_000); // ~1s at 80MHz/40000
    println!("wdt enabled after={}", wdt::timg0_enabled());
    for i in 0..5 {
        wdt::feed_timg0();
        println!("fed {}", i);
        hasard_time::Timer::after_millis(200).await;
    }
    wdt::disable_timg0();
    println!("wdt disabled ok={}", !wdt::timg0_enabled());
    loop { hasard_time::Timer::after_millis(1000).await; }
}

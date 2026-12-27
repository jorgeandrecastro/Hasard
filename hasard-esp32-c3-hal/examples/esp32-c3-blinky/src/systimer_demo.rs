//! SYSTIMER demo.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_println::println;
use hasard_esp32_c3_hal as hal;
use hasard_esp32_c3_hal::systimer;

esp_bootloader_esp_idf::esp_app_desc!();

#[hasard_executor::main(entry = "esp_riscv_rt::entry")]
async fn main(_spawner: hasard_executor::Spawner) {
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    hal::time_driver::init();

    let a = systimer::unit0();
    hasard_time::Timer::after_millis(10).await;
    let b = systimer::unit0();
    let delta = b.wrapping_sub(a);
    println!("systimer a={} b={} delta={}", a as u32, b as u32, delta as u32);
    println!("systimer advances={}", delta > 0);
    loop { hasard_time::Timer::after_millis(1000).await; }
}

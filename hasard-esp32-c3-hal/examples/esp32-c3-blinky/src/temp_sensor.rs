//! Internal temperature sensor (TSENS) demo.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_println::println;
use hasard_esp32_c3_hal as hal;
use hasard_esp32_c3_hal::tsens::Tsens;
use hasard_time::Timer as Delay;

esp_bootloader_esp_idf::esp_app_desc!();

#[hasard_executor::main(entry = "esp_riscv_rt::entry")]
async fn main(_spawner: hasard_executor::Spawner) {
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    hal::time_driver::init();

    let tsens = Tsens::default();
    Delay::after_millis(2).await; // let sensor stabilize
    println!("TSENS ready");

    loop {
        let raw = tsens.read_raw();
        let c = tsens.read_celsius();
        println!("temp: {c:.2} C (raw={raw})");
        Delay::after_millis(1000).await;
    }
}

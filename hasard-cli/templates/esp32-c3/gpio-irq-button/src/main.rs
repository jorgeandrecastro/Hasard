//! GPIO IRQ: wait for BOOT button (GPIO9) presses.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_println::println;
use hasard_esp32_c3_hal as hal;
use hasard_esp32_c3_hal::gpio::{Input, Pin, Pull};

esp_bootloader_esp_idf::esp_app_desc!();

#[hasard_executor::main(entry = "esp_riscv_rt::entry")]
async fn main(_spawner: hasard_executor::Spawner) {
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    hal::time_driver::init();

    let mut button = Input::new(Pin::<9>::new(), Pull::Up);
    println!("Press BOOT (GPIO9)...");
    let mut count: u32 = 0;
    loop {
        button.wait_for_falling_edge().await;
        count += 1;
        println!("press #{count}");
    }
}

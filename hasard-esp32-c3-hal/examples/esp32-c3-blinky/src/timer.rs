//! TIMG0 counter demo.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_println::println;
use hasard_esp32_c3_hal as hal;
use hasard_esp32_c3_hal::timer::{Timer, TimerGroup};
use hasard_time::Timer as Delay;

esp_bootloader_esp_idf::esp_app_desc!();

#[hasard_executor::main(entry = "esp_riscv_rt::entry")]
async fn main(_spawner: hasard_executor::Spawner) {
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    hal::time_driver::init();

    let mut timer = Timer::new(TimerGroup::Timg0).expect("timer");
    timer.start(80).expect("start"); // 1 MHz (80_000_000/80)
    println!("TIMG0 running @1MHz");

    loop {
        let a = timer.now();
        Delay::after_millis(100).await;
        let b = timer.now();
        println!("delta={} us (expected ~100000)", b.wrapping_sub(a));
    }
}

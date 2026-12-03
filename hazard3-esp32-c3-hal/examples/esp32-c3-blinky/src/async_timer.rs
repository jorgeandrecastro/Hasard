#![no_std]
#![no_main]

use esp_backtrace as _;
use hazard3_esp32_c3_hal as hal;
use hazard3_time::{Duration, Timer};
esp_bootloader_esp_idf::esp_app_desc!();

#[hazard3_executor::main(entry = "esp_riscv_rt::entry")]
async fn main(_spawner: hazard3_executor::Spawner) {
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    hal::time_driver::init();

    let mut led = hal::gpio::Pin::<8>::new();
    led.set_as_output();

    loop {
        led.set_high();
        Timer::after(Duration::from_millis(500)).await;
        led.set_low();
        Timer::after(Duration::from_millis(500)).await;
    }
}

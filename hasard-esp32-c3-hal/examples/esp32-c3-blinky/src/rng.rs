//! Hardware RNG demo.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_println::println;
use hasard_esp32_c3_hal as hal;
use hasard_esp32_c3_hal::rng::Rng;
use hasard_time::Timer as Delay;

esp_bootloader_esp_idf::esp_app_desc!();

#[hasard_executor::main(entry = "esp_riscv_rt::entry")]
async fn main(_spawner: hasard_executor::Spawner) {
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    hal::time_driver::init();

    let mut rng = Rng::new();
    println!("RNG ready");
    loop {
        let a = rng.random();
        let b = rng.random();
        let mut buf = [0u8; 8];
        rng.read(&mut buf);
        println!("rng: {:08x} {:08x} {:02x?}", a, b, buf);
        Delay::after_millis(1000).await;
    }
}

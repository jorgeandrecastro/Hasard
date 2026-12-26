//! RSA modular exponentiation demo (1024-bit).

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

    // 1024-bit: n=2^1023+1, base=2, e=5 => 32
    let mut n = [0u32;32]; n[0]=1; n[31]=0x80000000;
    let mut base = [0u32;32]; base[0]=2;
    let mut e = [0u32;32]; e[0]=5;
    let mut rparam = [0u32;32]; rparam[0]=4; // 2^2048 mod n = 4
    let mut expected = [0u32;32]; expected[0]=32;
    let mut out = [0u32;32];
    hasard_esp32_c3_hal::rsa::modexp(&base, &e, &n, &rparam, 0xffffffff, &mut out).expect("modexp");
    println!("modexp ok={}", out == expected);
    loop { hasard_time::Timer::after_millis(1000).await; }
}

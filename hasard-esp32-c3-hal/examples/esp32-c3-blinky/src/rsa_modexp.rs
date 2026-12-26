//! RSA modular exponentiation demo (512-bit).

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_println::println;
use hasard_esp32_c3_hal as hal;
use hasard_esp32_c3_hal::rsa;

esp_bootloader_esp_idf::esp_app_desc!();

#[hasard_executor::main(entry = "esp_riscv_rt::entry")]
async fn main(_spawner: hasard_executor::Spawner) {
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    hal::time_driver::init();

    // simple: n = 2^511+1, base=2, e=3 => 8
    let mut n = [0u32;16]; n[0]=1; n[15]=0x80000000;
    let mut base = [0u32;16]; base[0]=2;
    let mut e = [0u32;16]; e[0]=3;
    let mut rparam = [0u32;16]; rparam[0]=4; // 2^1024 mod (2^511+1) = 4
    let mut expected = [0u32;16]; expected[0]=8;
    let mut out = [0u32;16];
    rsa::modexp(&base, &e, &n, &rparam, 0xffffffff, &mut out).expect("modexp");
    println!("modexp ok={} out0={:x} out1={:x} out15={:x}", out == expected, out[0], out[1], out[15]);
    loop { hasard_time::Timer::after_millis(1000).await; }
}

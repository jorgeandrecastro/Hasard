//! HMAC-SHA256 demo (RFC 4231).

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_println::println;
use hasard_esp32_c3_hal as hal;
use hasard_crypto::HmacSha256;

esp_bootloader_esp_idf::esp_app_desc!();

#[hasard_executor::main(entry = "esp_riscv_rt::entry")]
async fn main(_spawner: hasard_executor::Spawner) {
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    hal::time_driver::init();

    // RFC 4231 case 1
    let key = [0x0bu8; 20];
    let data = b"Hi There";
    let mut m = HmacSha256::new(&key);
    m.update(data);
    let tag = m.finalize();
    let expected: [u8;32] = [
        0xb0,0x34,0x4c,0x61,0xd8,0xdb,0x38,0x53,0x5c,0xa8,0xaf,0xce,0xaf,0x0b,0xf1,0x2b,
        0x88,0x1d,0xc2,0x00,0xc9,0x83,0x3d,0xa7,0x26,0xe9,0x37,0x6c,0x2e,0x32,0xcf,0xf7,
    ];
    println!("hmac256 ok={}", tag == expected);
    loop { hasard_time::Timer::after_millis(1000).await; }
}

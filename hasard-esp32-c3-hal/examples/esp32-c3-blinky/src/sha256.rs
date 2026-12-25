//! SHA-256 hardware accelerator demo (streaming / multi-block).

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_println::println;
use hasard_esp32_c3_hal as hal;
use hasard_esp32_c3_hal::sha::{self, Sha256};

esp_bootloader_esp_idf::esp_app_desc!();

fn eq(a: &[u8; 32], b: &[u8; 32]) -> bool { a == b }

#[hasard_executor::main(entry = "esp_riscv_rt::entry")]
async fn main(_spawner: hasard_executor::Spawner) {
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    hal::time_driver::init();

    // NIST "abc"
    let d = sha::sha256(b"abc").expect("sha256");
    let v1: [u8; 32] = [
        0xba, 0x78, 0x16, 0xbf, 0x8f, 0x1, 0xcf, 0xea, 0x41, 0x41, 0x40, 0xde, 0x5d, 0xae,
        0x22, 0x23, 0xb0, 0x03, 0x61, 0xa3, 0x96, 0x17, 0x7a, 0x9c, 0xb4, 0x10, 0xff, 0x61,
        0xf2, 0x00, 0x15, 0xad,
    ];
    println!("abc ok={}", eq(&d, &v1));

    // NIST 2 blocks: "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq" (56B)
    let msg = b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
    let d2 = sha::sha256(msg).expect("sha256");
    let v2: [u8; 32] = [
        0x24, 0x8d, 0x6a, 0x61, 0xd2, 0x06, 0x38, 0xb8, 0xe5, 0xc0, 0x26, 0x93, 0x0c, 0x3e,
        0x60, 0x39, 0xa3, 0x3c, 0xe4, 0x59, 0x64, 0xff, 0x21, 0x67, 0xf6, 0xec, 0xed, 0xd4,
        0x19, 0xdb, 0x06, 0xc1,
    ];
    println!("2block ok={}", eq(&d2, &v2));

    // streaming split
    let mut s = Sha256::new();
    s.update(&msg[..10]);
    s.update(&msg[10..30]);
    s.update(&msg[30..]);
    let d3 = s.finish();
    println!("stream ok={}", eq(&d3, &v2));

    loop { hasard_time::Timer::after_millis(1000).await; }
}

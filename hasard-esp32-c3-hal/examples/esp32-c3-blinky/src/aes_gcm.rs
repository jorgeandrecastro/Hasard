//! AES-128/256 GCM hardware-accelerated (AES) + software GHASH demo.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_println::println;
use hasard_esp32_c3_hal as hal;
use hasard_crypto::{Aes128Gcm, Aes256Gcm};

esp_bootloader_esp_idf::esp_app_desc!();

#[hasard_executor::main(entry = "esp_riscv_rt::entry")]
async fn main(_spawner: hasard_executor::Spawner) {
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    hal::time_driver::init();

    // NIST SP 800-38D TC2 (AES-128)
    let key = [0u8;16];
    let nonce = [0u8;12];
    let mut buf = [0u8;16];
    let cipher = Aes128Gcm::new(&key);
    let tag = cipher.encrypt(&nonce, &[], &mut buf).unwrap();
    let ct: [u8;16] = [0x03,0x88,0xda,0xce,0x60,0xb6,0xa3,0x92,0xf3,0x28,0xc2,0xb9,0x71,0xb2,0xfe,0x78];
    let etag:[u8;16]= [0xab,0x6e,0x47,0xd4,0x2c,0xec,0x13,0xbd,0xf5,0x3a,0x67,0xb2,0x12,0x57,0xbd,0xdf];
    let enc_ok = buf == ct && tag == etag;
    let mut pt = buf;
    let dec_ok = cipher.decrypt(&nonce, &[], &mut pt, &tag).is_ok() && pt == [0u8;16];
    println!("gcm128 enc={} dec={}", enc_ok, dec_ok);

    // AES-256 GCM NIST SP 800-38D TC14: key/iv/pt zero
    let key256 = [0u8;32];
    let mut buf2 = [0u8;16];
    let c2 = Aes256Gcm::new(&key256);
    let tag2 = c2.encrypt(&nonce, &[], &mut buf2).unwrap();
    let ct2:[u8;16]=[0xce,0xa7,0x40,0x3d,0x4d,0x60,0x6b,0x6e,0x07,0x4e,0xc5,0xd3,0xba,0xf3,0x9d,0x18];
    let et2:[u8;16]=[0xd0,0xd1,0xc8,0xa7,0x99,0x99,0x6b,0xf0,0x26,0x5b,0x98,0xb5,0xd4,0x8a,0xb9,0x19];
    let enc2 = buf2 == ct2 && tag2 == et2;
    let mut pt2 = buf2;
    let dec2 = c2.decrypt(&nonce, &[], &mut pt2, &tag2).is_ok() && pt2 == [0u8;16];
    println!("gcm256 enc={} dec={}", enc2, dec2);

    loop { hasard_time::Timer::after_millis(1000).await; }
}

//! Async loopback test for SPI2 (exercises the `spi-irq` wake path).
//!
//! Wiring: jumper MOSI (GPIO7) -> MISO (GPIO2). SCLK = GPIO6.
//! Build/flash with the `esp32-c3-blinky` crate (it enables `spi-irq`).

#![no_std]
#![no_main]

use embedded_hal_async::spi::SpiBus;
use esp_backtrace as _;
use esp_println::println;
use hasard_esp32_c3_hal as hal;
use hasard_esp32_c3_hal::spi::{Config, Mode, Spi2};
use hasard_time::Timer;

esp_bootloader_esp_idf::esp_app_desc!();

const SCLK: u8 = 6;
const MOSI: u8 = 7;
const MISO: u8 = 2;

fn pattern(buf: &mut [u8], seed: u8) {
    for (i, b) in buf.iter_mut().enumerate() {
        *b = (i as u8).wrapping_mul(37).wrapping_add(seed);
    }
}

#[hasard_executor::main(entry = "esp_riscv_rt::entry")]
async fn main(_spawner: hasard_executor::Spawner) {
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    hal::time_driver::init();

    println!(
        "=== Async SPI2 loopback (spi-irq) GPIO{} -> GPIO{} ===",
        MOSI, MISO
    );

    let mut spi = Spi2::new(
        SCLK,
        MOSI,
        MISO,
        Config::new().frequency(1_000_000).mode(Mode::Mode0),
    )
    .expect("SPI init");

    let mut failures: u32 = 0;
    let mut tx = [0u8; 200];
    let mut rx = [0u8; 200];

    let modes = [
        (Mode::Mode0, "Mode0"),
        (Mode::Mode1, "Mode1"),
        (Mode::Mode2, "Mode2"),
        (Mode::Mode3, "Mode3"),
    ];

    for (idx, (mode, name)) in modes.iter().enumerate() {
        spi.set_config(Config::new().frequency(4_000_000).mode(*mode))
            .expect("set_config");
        for &len in &[1usize, 5, 63, 64, 65, 200] {
            let seed = (len as u8) ^ ((idx as u8) * 17);
            pattern(&mut tx[..len], seed);
            rx[..len].fill(0);

            if SpiBus::transfer(&mut spi, &mut rx[..len], &tx[..len])
                .await
                .is_err()
                || rx[..len] != tx[..len]
            {
                println!("FAIL {name} transfer len={len}");
                if len == 1 {
                    println!("  tx={:02x?} rx={:02x?}", &tx[..1], &rx[..1]);
                }
                failures += 1;
            }

            let mut buf = [0u8; 200];
            buf[..len].copy_from_slice(&tx[..len]);
            if SpiBus::transfer_in_place(&mut spi, &mut buf[..len])
                .await
                .is_err()
                || buf[..len] != tx[..len]
            {
                println!("FAIL {name} transfer_in_place len={len}");
                failures += 1;
            }
        }
        println!("{name} @ 4 MHz: ok");
    }

    pattern(&mut tx[..128], 0x5A);
    if SpiBus::write(&mut spi, &tx[..128]).await.is_err() || SpiBus::flush(&mut spi).await.is_err() {
        println!("FAIL write/flush");
        failures += 1;
    } else {
        println!("write/flush: ok");
    }

    if failures == 0 {
        println!("=== ALL ASYNC SPI TESTS PASS ===");
    } else {
        println!("=== {failures} FAILURE(S) ===");
    }

    loop {
        Timer::after_millis(1000).await;
    }
}

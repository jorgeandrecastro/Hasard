//! Test loopback du pilote SPI2.
//!
//! Câblage : relier MOSI (GPIO7) à MISO (GPIO2) avec un fil.
//! SCLK = GPIO6 (aucun périphérique nécessaire).
//!
//! Le test vérifie, pour chaque mode et chaque fréquence, que les données
//! reçues sont identiques aux données envoyées, pour des longueurs aux limites
//! du FIFO (1, 63, 64, 65, 129 octets...). Il vérifie aussi le mode TX-only
//! et la garde d'instance unique.

#![no_std]
#![no_main]

use embedded_hal::spi::SpiBus;
use esp_backtrace as _;
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

use hasard_esp32_c3_hal::spi::{Config, Error, Mode, Spi2};

const SCLK: u8 = 6;
const MOSI: u8 = 7;
const MISO: u8 = 2;

const MODES: [(Mode, &str); 4] = [
    (Mode::Mode0, "Mode0"),
    (Mode::Mode1, "Mode1"),
    (Mode::Mode2, "Mode2"),
    (Mode::Mode3, "Mode3"),
];

const FREQUENCIES: [u32; 5] = [1_000_000, 4_000_000, 10_000_000, 20_000_000, 40_000_000];

const LENGTHS: [usize; 11] = [1, 2, 3, 4, 5, 63, 64, 65, 128, 129, 200];

fn pattern(buf: &mut [u8], seed: u8) {
    for (i, b) in buf.iter_mut().enumerate() {
        *b = (i as u8).wrapping_mul(37).wrapping_add(seed);
    }
}

/// Retourne le nombre d'échecs pour la configuration courante.
fn run_lengths(spi: &mut Spi2) -> u32 {
    let mut failures = 0;
    let mut tx = [0u8; 256];
    let mut rx = [0u8; 256];

    for &len in LENGTHS.iter() {
        pattern(&mut tx[..len], len as u8);
        rx[..len].fill(0);

        // transfer (full-duplex).
        if spi.transfer(&mut rx[..len], &tx[..len]).is_err() || rx[..len] != tx[..len] {
            println!("    FAIL transfer, len = {}", len);
            if len == 1 {
                println!("      tx = {:02x?}", &tx[..1]);
                println!("      rx = {:02x?}", &rx[..1]);
            }
            failures += 1;
        }

        // transfer_in_place.
        let mut buf = [0u8; 256];
        buf[..len].copy_from_slice(&tx[..len]);
        if spi.transfer_in_place(&mut buf[..len]).is_err() || buf[..len] != tx[..len] {
            println!("    FAIL transfer_in_place, len = {}", len);
            failures += 1;
        }
    }

    // write seul puis flush.
    if spi.write(&tx[..100]).is_err() || spi.flush().is_err() {
        println!("    FAIL write/flush");
        failures += 1;
    }

    failures
}

#[esp_riscv_rt::entry]
fn main() -> ! {
    // Needed so the `spi-irq` handler binding works (mtvec/CLIC setup);
    // harmless for the blocking trait calls used below.
    let _peripherals = esp_hal::init(esp_hal::Config::default());

    println!("=== Test loopback SPI2 (GPIO{} -> GPIO{}) ===", MOSI, MISO);

    let mut total_failures = 0u32;

    {
        let mut spi = Spi2::new(
            SCLK,
            MOSI,
            MISO,
            Config::new().frequency(FREQUENCIES[0]).mode(Mode::Mode0),
        )
        .expect("SPI initialization failed");

        // Garde d'instance unique.
        match Spi2::new(SCLK, MOSI, MISO, Config::new()) {
            Err(Error::InUse) => println!("OK   : seconde instance refusee (InUse)"),
            _ => {
                println!("FAIL : une seconde instance a ete acceptee");
                total_failures += 1;
            }
        }

        for (mode, mode_name) in MODES.iter() {
            for &hz in FREQUENCIES.iter() {
                let config = Config::new().frequency(hz).mode(*mode);
                match spi.set_config(config) {
                    Ok(()) => {}
                    Err(e) => {
                        println!("FAIL set_config({}, {} Hz): {:?}", mode_name, hz, e);
                        total_failures += 1;
                        continue;
                    }
                }

                let failures = run_lengths(&mut spi);
                println!(
                    "{} @ {} Hz (reel {} Hz): {}",
                    mode_name,
                    hz,
                    spi.actual_frequency(),
                    if failures == 0 { "PASS" } else { "FAIL" }
                );
                total_failures += failures;
            }
        }
    } // `spi` est libere ici (Drop).

    // Mode TX-only : la lecture doit etre refusee, l'ecriture doit fonctionner.
    {
        let mut spi = Spi2::new_tx_only(SCLK, MOSI, Config::new().frequency(10_000_000))
            .expect("TX-only initialization failed (Drop a-t-il libere le bus ?)");

        let mut rx = [0u8; 4];
        match spi.read(&mut rx) {
            Err(Error::RxDisabled) => println!("OK   : lecture refusee en TX-only"),
            _ => {
                println!("FAIL : lecture acceptee en TX-only");
                total_failures += 1;
            }
        }

        if spi.write(&[0xA5; 130]).is_ok() && spi.flush().is_ok() {
            println!("OK   : ecriture TX-only (130 octets)");
        } else {
            println!("FAIL : ecriture TX-only");
            total_failures += 1;
        }
    }

    if total_failures == 0 {
        println!("=== TOUS LES TESTS PASSENT ===");
    } else {
        println!("=== {} ECHEC(S) ===", total_failures);
    }

    loop {
        core::hint::spin_loop();
    }
}
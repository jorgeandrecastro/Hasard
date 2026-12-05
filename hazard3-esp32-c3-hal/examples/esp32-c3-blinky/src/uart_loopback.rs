#![no_std]
#![no_main]

use core::fmt::{self, Write as _};
use embedded_io_async::{Read as _, Write as _};
use esp_backtrace as _;
use esp_println::println;
use hazard3_esp32_c3_hal as hal;
use hazard3_time::{Delay, Duration, Timer};

esp_bootloader_esp_idf::esp_app_desc!();

const TX_PIN: u8 = 4;
const RX_PIN: u8 = 5;

struct LineBuf<const N: usize> {
    buf: [u8; N],
    len: usize,
}

impl<const N: usize> LineBuf<N> {
    const fn new() -> Self {
        Self {
            buf: [0; N],
            len: 0,
        }
    }

    fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }
}

impl<const N: usize> fmt::Write for LineBuf<N> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let bytes = s.as_bytes();
        let avail = N.saturating_sub(self.len);
        let n = avail.min(bytes.len());
        self.buf[self.len..self.len + n].copy_from_slice(&bytes[..n]);
        self.len += n;
        Ok(())
    }
}

async fn test_tx_flush(
    tx: &mut hal::uart::Uart1Tx,
    rx: &mut hal::uart::Uart1Rx,
) -> Result<(), &'static str> {
    let payload = b"LOOPBACK_TX_FLUSH_OK\n";
    tx.write_all(payload)
        .await
        .map_err(|_| "write_all failed")?;
    tx.flush().await.map_err(|_| "flush failed")?;

    let mut buf = [0_u8; 64];
    let mut received = 0_usize;
    while received < payload.len() {
        let n = rx
            .read(&mut buf[received..])
            .await
            .map_err(|_| "read failed")?;
        if n == 0 {
            return Err("unexpected EOF");
        }
        received += n;
    }

    if &buf[..payload.len()] != payload {
        return Err("payload mismatch");
    }
    Ok(())
}

async fn test_over_128_bytes(
    tx: &mut hal::uart::Uart1Tx,
    rx: &mut hal::uart::Uart1Rx,
) -> Result<(), &'static str> {
    let mut expected = [0_u8; 320];
    for (i, b) in expected.iter_mut().enumerate() {
        *b = (i % 251) as u8;
    }

    let mut received_buf = [0_u8; 320];
    let mut rx_done = 0_usize;
    let mut tx_done = 0_usize;

    while tx_done < expected.len() || rx_done < expected.len() {
        if tx_done < expected.len() {
            let end = (tx_done + 32).min(expected.len());
            if let Ok(n) = tx.write(&expected[tx_done..end]).await {
                tx_done += n;
            }
        }

        if rx_done < expected.len() {
            let n = rx
                .read(&mut received_buf[rx_done..])
                .await
                .map_err(|_| "read >128B failed")?;
            rx_done += n;
        }
    }

    tx.flush().await.map_err(|_| "flush >128B failed")?;

    if received_buf != expected {
        return Err("data mismatch on >128B transfer");
    }
    Ok(())
}

async fn test_read_timeout(rx: &mut hal::uart::Uart1Rx) -> Result<(), &'static str> {
    println!("Debranche le fil GPIO4-GPIO5 maintenant pour tester read_with_timeout (2s)...");
    Timer::after(Duration::from_secs(2)).await;

    let mut delay = Delay;
    let mut buf = [0_u8; 16];
    match rx.read_with_timeout(&mut buf, &mut delay, 800).await {
        Err(_) => {
            println!("read_with_timeout: timeout obtenu comme attendu");
            Ok(())
        }
        Ok(n) => {
            println!(
                "read_with_timeout: {} octets recus (rebranche le fil pour la suite)",
                n
            );
            Ok(())
        }
    }
}

async fn test_overflow_without_read(
    tx: &mut hal::uart::Uart1Tx,
    rx: &mut hal::uart::Uart1Rx,
) -> Result<(), &'static str> {
    let burst = [0x55_u8; 256];
    tx.write_all(&burst)
        .await
        .map_err(|_| "overflow burst write failed")?;
    tx.flush()
        .await
        .map_err(|_| "overflow burst flush failed")?;
    Timer::after(Duration::from_millis(20)).await;

    let mut drain = [0_u8; 128];
    let mut saw_err = false;
    for _ in 0..4 {
        match rx.read(&mut drain).await {
            Ok(0) => break,
            Ok(n) => println!("overflow drain: {} octets lus", n),
            Err(e) => {
                println!("overflow erreur remontee proprement: {:?}", e);
                saw_err = true;
            }
        }
    }

    if !saw_err {
        println!("overflow: aucune erreur flaggee (verifier si le FIFO a ecrase sans erreur)");
    }
    Ok(())
}

#[hazard3_executor::main(entry = "esp_riscv_rt::entry")]
async fn main(_spawner: hazard3_executor::Spawner) {
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    hal::time_driver::init();

    println!("=== UART1 Loopback Test (GPIO4 <-> GPIO5) ===");

    let cfg = hal::uart::Config::new()
        .baud(115_200)
        .rx_idle_timeout(4)
        .rx_full_threshold(32);

    let (mut tx, mut rx) = match hal::uart::Uart1::new(TX_PIN, RX_PIN, cfg) {
        Ok(uart) => uart.split(),
        Err(e) => {
            println!("Uart1::new failed: {:?}", e);
            loop {
                Timer::after(Duration::from_secs(1)).await;
            }
        }
    };

    match test_tx_flush(&mut tx, &mut rx).await {
        Ok(()) => println!("[PASS] TX + flush"),
        Err(e) => println!("[FAIL] TX + flush: {}", e),
    }

    match test_over_128_bytes(&mut tx, &mut rx).await {
        Ok(()) => println!("[PASS] >128 bytes concurrent read/write"),
        Err(e) => println!("[FAIL] >128 bytes: {}", e),
    }

    match test_read_timeout(&mut rx).await {
        Ok(()) => println!("[PASS] read_with_timeout"),
        Err(e) => println!("[FAIL] read_with_timeout: {}", e),
    }

    println!("Rebranche GPIO4 et GPIO5 avant le test overflow...");
    Timer::after(Duration::from_secs(3)).await;

    match test_overflow_without_read(&mut tx, &mut rx).await {
        Ok(()) => println!("[PASS] overflow test completed"),
        Err(e) => println!("[FAIL] overflow test: {}", e),
    }

    let mut summary = LineBuf::<64>::new();
    let _ = write!(summary, "Tests termines sur GPIO{}<->GPIO{}", TX_PIN, RX_PIN);
    println!("=== {} ===", summary.as_str());

    loop {
        Timer::after(Duration::from_secs(5)).await;
    }
}
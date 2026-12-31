#![no_std]
#![no_main]

use core::fmt::Write as _;

use embedded_hal_bus::spi::ExclusiveDevice;
use hasard_executor::Spawner;
use hasard_rp as hal;
use hasard_rp::bind_interrupts;
use hasard_rp::dma;
use hasard_rp::gpio::{Level, Output};
use hasard_rp::i2c;
use hasard_rp::peripherals::{DMA_CH0, DMA_CH1, I2C0};
use hasard_rp::spi::{Config as SpiConfig, Spi};
use hasard_rp::time::Hertz;
use hasard_rfid_rc522::Rc522;
use hasard_ssd1306::Ssd1306;
use hasard_time::{Delay, Duration, Timer};
use panic_halt as _;
use rp2350_riscv_linker as _;

bind_interrupts!(struct Irqs {
    I2C0_IRQ => i2c::InterruptHandler<I2C0>;
    DMA_IRQ_0 => dma::InterruptHandler<DMA_CH0>, dma::InterruptHandler<DMA_CH1>;
});

struct LineBuf {
    buf: [u8; 32],
    len: usize,
}
impl LineBuf {
    const fn new() -> Self { Self { buf: [0; 32], len: 0 } }
    fn as_str(&self) -> &str { core::str::from_utf8(&self.buf[..self.len]).unwrap_or("") }
    fn clear(&mut self) { self.len = 0; }
}
impl core::fmt::Write for LineBuf {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let b = s.as_bytes();
        let n = b.len().min(self.buf.len().saturating_sub(self.len));
        self.buf[self.len..self.len + n].copy_from_slice(&b[..n]);
        self.len += n;
        Ok(())
    }
}

#[hasard_executor::main(entry = "riscv_rt::entry")]
async fn main(_spawner: Spawner) {
    let p = hal::init(Default::default());
    let mut led = Output::new(p.PIN_25, Level::Low);

    // OLED (I2C0)
    let mut i2c_cfg = i2c::Config::default();
    i2c_cfg.frequency = Hertz(100_000);
    let mut i2c = i2c::I2c::new(p.I2C0, p.PIN_5, p.PIN_4, Irqs, i2c_cfg);
    let addr = if i2c.write(0x3Cu8, &[0x00]).await.is_ok() { 0x3C } else { 0x3D };
    let mut oled = Ssd1306::new(i2c, addr);
    while oled.init().await.is_err() {
        Timer::after(Duration::from_millis(100)).await;
    }

    // RC522 (SPI0, mode 0, 1 MHz)
    let mut spi_cfg = SpiConfig::default();
    spi_cfg.frequency = Hertz(1_000_000);
    let spi = Spi::new(p.SPI0, p.PIN_18, p.PIN_19, p.PIN_16, p.DMA_CH0, p.DMA_CH1, Irqs, spi_cfg)
        .expect("SPI config");
    let cs = Output::new(p.PIN_17, Level::High);
    let spi_dev = ExclusiveDevice::new(spi, cs, Delay).expect("SPI device");
    let mut rfid = Rc522::new_with_timer(spi_dev);

    let mut line = LineBuf::new();
    oled.clear();
    let _ = oled.draw_str(0, 0, b"RC522 + SSD1306");
    match rfid.init().await {
        Ok(v) => {
            line.clear();
            let _ = write!(&mut line, "ver=0x{:02X} ready", v.0);
            let _ = oled.draw_str(0, 2, line.as_str().as_bytes());
        }
        Err(_) => {
            let _ = oled.draw_str(0, 2, b"init error");
        }
    }
    let _ = oled.flush().await;

    loop {
        led.toggle();
        match rfid.wait_for_card().await {
            Ok(card) => {
                let uid = card.uid.as_bytes();
                oled.clear();
                let _ = oled.draw_str(0, 0, b"CARD DETECTED");
                line.clear();
                let _ = write!(&mut line, "kind {:?}", card.kind());
                let _ = oled.draw_str(0, 2, line.as_str().as_bytes());
                line.clear();
                let _ = write!(&mut line, "uid:");
                for b in uid {
                    let _ = write!(&mut line, " {:02X}", b);
                }
                let _ = oled.draw_str(0, 4, line.as_str().as_bytes());
                let _ = oled.flush().await;
                let _ = rfid.halt().await;
            }
            Err(_) => {
                // no card / timeout: keep polling
            }
        }
        Timer::after(Duration::from_millis(200)).await;
    }
}

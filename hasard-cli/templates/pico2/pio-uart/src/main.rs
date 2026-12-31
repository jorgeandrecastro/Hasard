#![no_std]
#![no_main]

use core::fmt::Write as _;

use hasard_executor::Spawner;
use hasard_rp as hal;
use hasard_rp::bind_interrupts;
use hasard_rp::gpio::{Level, Output};
use hasard_rp::i2c;
use hasard_rp::peripherals::{I2C0, PIO0};
use hasard_rp::pio::{InterruptHandler as PioInterruptHandler, Pio};
use hasard_rp::pio_programs::uart::PioUart;
use hasard_rp::time::Hertz;
use hasard_ssd1306::Ssd1306;
use hasard_time::{Duration, Timer};
use panic_halt as _;
use rp2350_riscv_linker as _;

bind_interrupts!(struct Irqs {
    I2C0_IRQ => i2c::InterruptHandler<I2C0>;
    PIO0_IRQ_0 => PioInterruptHandler<PIO0>;
});

struct LineBuf {
    buf: [u8; 32],
    len: usize,
}
impl LineBuf {
    const fn new() -> Self {
        Self { buf: [0; 32], len: 0 }
    }
    fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }
    fn clear(&mut self) {
        self.len = 0;
    }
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

#[hasard_executor::main(executor = "hasard_rp::executor::Executor", entry = "riscv_rt::entry")]
async fn main(_spawner: Spawner) {
    let p = hal::init(Default::default());
    let mut led = Output::new(p.PIN_25, Level::Low);

    let mut config = i2c::Config::default();
    config.frequency = Hertz(100_000);
    let mut i2c = i2c::I2c::new(p.I2C0, p.PIN_5, p.PIN_4, Irqs, config);
    let addr = if i2c.write(0x3Cu8, &[0x00]).await.is_ok() { 0x3C } else { 0x3D };
    let mut oled = Ssd1306::new(i2c, addr);
    while oled.init().await.is_err() {
        Timer::after(Duration::from_millis(100)).await;
    }

    let Pio { mut common, sm0, sm1, .. } = Pio::new(p.PIO0, Irqs);
    let uart = PioUart::new(115_200, &mut common, sm0, sm1, p.PIN_0, p.PIN_1);
    let (mut tx, mut rx) = uart.split();

    let mut n: u32 = 0;
    let mut rx_count: u32 = 0;
    let mut last: u8 = b'-';
    let mut line = LineBuf::new();
    let mut txbuf = [0u8; 32];

    loop {
        led.toggle();
        n = n.wrapping_add(1);

        txbuf.fill(0);
        let mut w = LineBuf::new();
        let _ = write!(&mut w, "ping {}\r\n", n);
        let _ = tx.write(&w.buf[..w.len]).await;
        let _ = tx.flush().await;

        // Drain any looped-back bytes (jumper GPIO0->GPIO1).
        let mut b = [0u8; 1];
        let got = hasard_futures::select::select(
            rx.read(&mut b),
            Timer::after(Duration::from_millis(100)),
        )
        .await;
        if let hasard_futures::select::Either::First(()) = got {
            rx_count = rx_count.wrapping_add(1);
            last = b[0];
        }

        oled.clear();
        let _ = oled.draw_str(0, 0, b"PIO UART 115200");
        line.clear();
        let _ = write!(&mut line, "tx ping: {}", n);
        let _ = oled.draw_str(0, 2, line.as_str().as_bytes());
        line.clear();
        let _ = write!(&mut line, "rx n={} last=0x{:02x}", rx_count, last);
        let _ = oled.draw_str(0, 3, line.as_str().as_bytes());
        let _ = oled.draw_str(0, 5, b"jumper GP0->GP1");
        let _ = oled.flush().await;
        Timer::after(Duration::from_millis(900)).await;
    }
}

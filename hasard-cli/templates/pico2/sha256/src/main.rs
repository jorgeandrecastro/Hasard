#![no_std]
#![no_main]

use core::fmt::Write as _;
use core::sync::atomic::{AtomicU8, Ordering};

use hasard_executor::Spawner;
use hasard_rp as hal;
use hasard_rp::bind_interrupts;
use hasard_rp::gpio::{Level, Output};
use hasard_rp::i2c;
use hasard_rp::peripherals::I2C0;
use hasard_rp::sha256::Sha256;
use hasard_rp::time::Hertz;
use hasard_ssd1306::Ssd1306;
use hasard_time::{Duration, Timer};
use panic_halt as _;
use rp2350_riscv_linker as _;

static STATUS: AtomicU8 = AtomicU8::new(0);

bind_interrupts!(struct Irqs {
    I2C0_IRQ => i2c::InterruptHandler<I2C0>;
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
fn hex_byte(buf: &mut [u8; 2], b: u8) {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    buf[0] = HEX[(b >> 4) as usize];
    buf[1] = HEX[(b & 0x0f) as usize];
}
fn push_hex(line: &mut LineBuf, bytes: &[u8]) {
    let mut hb = [0u8; 2];
    for &b in bytes {
        hex_byte(&mut hb, b);
        let _ = line.write_str(core::str::from_utf8(&hb).unwrap());
    }
}

#[hasard_executor::task]
async fn blink_led(mut led: Output<'static>) {
    loop {
        let ms = match STATUS.load(Ordering::Relaxed) { 0 => 500, 1 => 120, _ => 1000 };
        led.set_high();
        Timer::after(Duration::from_millis(ms)).await;
        led.set_low();
        Timer::after(Duration::from_millis(ms)).await;
    }
}

#[hasard_executor::main(entry = "riscv_rt::entry")]
async fn main(spawner: Spawner) {
    let p = hal::init(Default::default());
    spawner.spawn(blink_led(Output::new(p.PIN_25, Level::Low)).expect("spawn blink_led"));

    let mut config = i2c::Config::default();
    config.frequency = Hertz(100_000);
    let mut i2c = i2c::I2c::new(p.I2C0, p.PIN_5, p.PIN_4, Irqs, config);

    let addr = if i2c.write(0x3Cu8, &[0x00]).await.is_ok() { 0x3C } else { 0x3D };
    let mut oled = Ssd1306::new(i2c, addr);
    while oled.init().await.is_err() { Timer::after(Duration::from_millis(100)).await; }

    let mut sha = Sha256::new(p.SHA256);
    let d_empty = sha.digest(b"");
    let d_abc = sha.digest(b"abc");
    let long = b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
    let d_long = sha.digest(long);

    let ok_e = d_empty.starts_with(&[0xe3, 0xb0, 0xc4, 0x42, 0x98, 0xfc, 0x1c, 0x14]);
    let ok_a = d_abc.starts_with(&[0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea]);
    let ok_l = d_long.starts_with(&[0x24, 0x8d, 0x6a, 0x61, 0xd2, 0x06, 0x38, 0xb8]);
    STATUS.store(if ok_e && ok_a && ok_l { 2 } else { 1 }, Ordering::Relaxed);

    let mut line = LineBuf::new();
    loop {
        oled.clear();
        let _ = oled.draw_str(0, 0, b"SHA256 RP2350");
        line.clear(); let _ = write!(&mut line, "e {}  a {}", if ok_e {"OK"} else {"BAD"}, if ok_a {"OK"} else {"BAD"}); let _ = oled.draw_str(0, 2, line.as_str().as_bytes());
        line.clear(); push_hex(&mut line, &d_empty[..8]); let _ = oled.draw_str(0, 3, line.as_str().as_bytes());
        line.clear(); let _ = write!(&mut line, "l {}", if ok_l {"OK"} else {"BAD"}); let _ = oled.draw_str(0, 5, line.as_str().as_bytes());
        line.clear(); push_hex(&mut line, &d_long[..8]); let _ = oled.draw_str(0, 6, line.as_str().as_bytes());
        let _ = oled.flush().await;
        Timer::after(Duration::from_millis(1000)).await;
    }
}

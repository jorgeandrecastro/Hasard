#![no_std]
#![no_main]

use core::future::Future;
use core::pin::pin;
use core::task::{Context, Poll, Waker};

use hasard_ch32::{
    entry,
    exti::{Edge, ExtiInput},
    gpio::{PA0, PB6, PB7, Pull},
    i2c::{Config as I2cConfig, I2c, I2c1},
};
use hasard_ssd1306::Ssd1306;
use panic_halt as _;

type Bus = I2c<I2c1, PB6, PB7>;

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
        core::hint::spin_loop();
    }
}

fn show(oled: &mut Ssd1306<Bus>, presses: u32, irqs: u32) {
    oled.clear();
    oled.draw_rect(0, 0, 127, 63, true);
    oled.draw_text(8, 1, "CH32 GPIO IRQ");
    let mut line = *b"Press:          ";
    write_num(&mut line[7..], presses);
    oled.draw_text(8, 3, core::str::from_utf8(&trim0(&line)).unwrap_or("Press: ?"));
    let mut line2 = *b"IRQs:           ";
    write_num(&mut line2[6..], irqs);
    oled.draw_text(8, 4, core::str::from_utf8(&trim0(&line2)).unwrap_or("IRQs: ?"));
    oled.draw_text(8, 6, "PA0 press=GND");
    let _ = block_on(oled.flush());
}

fn write_num(dst: &mut [u8], mut n: u32) {
    let mut buf = [b'0'; 10];
    let mut i = buf.len();
    if n == 0 { i -= 1; buf[i] = b'0'; }
    else { while n > 0 && i > 0 { i -= 1; buf[i] = b'0' + (n % 10) as u8; n /= 10; } }
    let nstr = &buf[i..];
    let len = nstr.len().min(dst.len());
    dst[..len].copy_from_slice(&nstr[..len]);
}
fn trim0(b: &[u8]) -> &[u8] {
    let mut end = b.len();
    while end > 0 && b[end - 1] == 0 { end -= 1; }
    &b[..end]
}

async fn run(mut oled: Ssd1306<Bus>, mut btn: ExtiInput<0, 0>) -> ! {
    let mut presses: u32 = 0;
    show(&mut oled, presses, btn.irq_count());
    loop {
        btn.wait_for_low().await; // press (pull-up -> GND)
        presses = presses.wrapping_add(1);
        show(&mut oled, presses, btn.irq_count());
        // simple debounce: wait for release
        btn.wait_for_high().await;
    }
}

#[entry]
fn main() -> ! {
    hasard_ch32::time_driver::init();
    let i2c = I2c::<I2c1, PB6, PB7>::new(PB6::new(), PB7::new(), I2cConfig::default().frequency(100_000))
        .expect("PB6/PB7 I2C1 pins");
    let mut oled = Ssd1306::new(i2c, 0x3C);
    let _ = block_on(oled.init());

    let btn = ExtiInput::new(PA0::new(), Pull::Up, Edge::Both);
    block_on(run(oled, btn))
}

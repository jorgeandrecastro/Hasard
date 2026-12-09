#![no_std]
#![no_main]

use core::future::Future;
use core::pin::pin;
use core::task::{Context, Poll, Waker};

use hasard_ch32::{
    entry,
    gpio::{PB6, PB7},
    i2c::{Config, I2c1},
};
use hasard_ssd1306::Ssd1306;
use panic_halt as _;

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let waker = Waker::noop();
    let mut context = Context::from_waker(waker);

    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
        core::hint::spin_loop();
    }
}

async fn show_oled(mut oled: Ssd1306<hasard_ch32::i2c::I2c<I2c1, PB6, PB7>>) {
    if oled.init().await.is_err() {
        loop {
            core::hint::spin_loop();
        }
    }

    oled.draw_rect(0, 0, 127, 63, true);
    oled.draw_text(8, 1, "Hasard");
    oled.draw_text(8, 3, "CH32V203C8T6");
    oled.draw_text(8, 5, "I2C SSD1306");
    if oled.flush().await.is_err() {
        loop {
            core::hint::spin_loop();
        }
    }
}

#[entry]
fn main() -> ! {
    hasard_ch32::time_driver::init();

    let i2c = hasard_ch32::i2c::I2c::<I2c1, PB6, PB7>::new(
        PB6::new(),
        PB7::new(),
        Config::default().frequency(100_000),
    )
    .expect("PB6/PB7 I2C1 pins");

    let oled = Ssd1306::new(i2c, 0x3C);
    let _ = block_on(show_oled(oled));
    loop {
        core::hint::spin_loop();
    }
}

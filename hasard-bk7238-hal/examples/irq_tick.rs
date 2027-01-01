#![no_std]
#![no_main]

use core::cell::UnsafeCell;
use core::fmt::Write as _;
use core::future::Future;
use core::pin::pin;
use core::sync::atomic::{compiler_fence, Ordering};
use core::task::{Context, Poll, Waker};

use hasard_bk7238_hal::gpio::Pin;
use hasard_bk7238_hal::i2c::{enable_clocks as i2c_clocks, I2c2};
use hasard_bk7238_hal::interrupt;
use hasard_bk7238_hal::pac;
use hasard_bk7238_hal::time_driver::{init as timer_init, now_micros, TimerDriver};
use hasard_bk7238_hal::uart::{enable_clocks as uart_clocks, Uart2};
use hasard_bk7238_hal::wdt::feed as wdt_feed;
use hasard_ssd1306::Ssd1306;
use hasard_time_driver::time_driver_impl;
use panic_halt as _;

time_driver_impl!(static TIME_DRIVER: TimerDriver = TimerDriver);

struct Tick(UnsafeCell<u32>);
unsafe impl Sync for Tick {}
static TICKS: Tick = Tick(UnsafeCell::new(0));

fn on_timer_irq() {
    let timer = unsafe { pac::Timer::steal() };
    timer
        .timer0_2_ctl()
        .modify(|_, w| w.timerctl1_int_bit().set_bit());
    unsafe {
        let p = TICKS.0.get();
        *p = (*p).wrapping_add(1);
    }
}

fn ticks() -> u32 {
    interrupt::mask_irq();
    compiler_fence(Ordering::SeqCst);
    let v = unsafe { *TICKS.0.get() };
    compiler_fence(Ordering::SeqCst);
    interrupt::unmask_irq();
    v
}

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

fn delay_ms(ms: u64) {
    let start = now_micros();
    while now_micros().wrapping_sub(start) < ms * 1_000 {
        core::hint::spin_loop();
    }
}

fn draw_status(oled: &mut Ssd1306<I2c2>, hb: u32, tk: u32) {
    let mut b = heapless::String::<21>::new();
    oled.clear();
    oled.draw_str(0, 0, b"BK7238 IRQ TICK");
    let _ = write!(b, "hb {:>5}", hb);
    oled.draw_str(0, 2, b.as_bytes());
    b.clear();
    let _ = write!(b, "tk {:>5}", tk);
    oled.draw_str(0, 4, b.as_bytes());
}

async fn run(mut oled: Ssd1306<I2c2>, mut uart: Uart2) {
    let _ = writeln!(uart, "Hasard BK7238 irq-tick boot");
    let mut led = Pin::<6>::new().into_output(false);
    let _ = led.set_high();

    while oled.init().await.is_err() {
        wdt_feed(&unsafe { pac::Wdt::steal() });
        delay_ms(200);
    }

    let per = unsafe { pac::Peripherals::steal() };
    interrupt::register(pac::memory_map::IRQ_TIMER, on_timer_irq).unwrap();
    per.timer
        .timer1_cnt()
        .write(|w| unsafe { w.bits(26_000_000 - 1) });
    per.timer.timer0_2_ctl().modify(|_, w| {
        w.timerctl1_en_bit().set_bit();
        w.timerctl1_int_bit().set_bit()
    });
    draw_status(&mut oled, 0, 0);
    let _ = oled.flush().await;

    interrupt::enable_line(&per.icu, pac::memory_map::IRQ_TIMER).unwrap();
    interrupt::unmask_irq();

    let mut last = 0u32;
    let mut beat: u32 = 0;
    let mut next = now_micros().wrapping_add(500_000);
    loop {
        let t = ticks();
        if t != last {
            last = t;
            let _ = writeln!(uart, "IRQ tick={t}");
        }
        let now = now_micros();
        if now >= next {
            next = now.wrapping_add(500_000);
            wdt_feed(&per.wdt);
            beat = beat.wrapping_add(1);
            let _ = if (beat & 1) == 0 {
                led.set_high()
            } else {
                led.set_low()
            };
            draw_status(&mut oled, beat, t);
            let _ = oled.flush().await;
            let _ = writeln!(uart, "hb={} tk={}", beat, t);
        }
        core::hint::spin_loop();
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn main() -> ! {
    let per = unsafe { pac::Peripherals::steal() };

    timer_init(&per.icu, &per.timer);
    wdt_feed(&per.wdt);

    let _tx = Pin::<0>::new().into_uart2_tx();
    let _rx = Pin::<1>::new().into_uart2_rx();
    uart_clocks(&per.icu);
    let uart = Uart2::new(per.uart2, 115_200);

    let _scl = Pin::<24>::new().into_i2c2_scl();
    let _sda = Pin::<26>::new().into_i2c2_sda();
    i2c_clocks(&per.icu);
    let i2c = I2c2::new(per.i2c2, 400_000);
    let oled = Ssd1306::new(i2c, 0x3C);

    block_on(run(oled, uart));

    loop {
        core::hint::spin_loop();
    }
}

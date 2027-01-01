#![no_std]
#![no_main]

use core::fmt::Write as _;

use hasard_bk7238_hal::gpio::Pin;
use hasard_bk7238_hal::i2c::{enable_clocks as i2c_clocks, I2c2};
use hasard_bk7238_hal::pac;
use hasard_bk7238_hal::pwm::{Channel, Group, Pwm};
use hasard_bk7238_hal::time_driver::{init as timer_init, now_micros, TimerDriver};
use hasard_bk7238_hal::uart::{enable_clocks as uart_clocks, Uart2};
use hasard_bk7238_hal::wdt::feed as wdt_feed;
use hasard_ssd1306::Ssd1306;
use hasard_time_driver::time_driver_impl;
use panic_halt as _;

time_driver_impl!(static TIME_DRIVER: TimerDriver = TimerDriver);

fn delay_ms(ms: u64) {
    let start = now_micros();
    while now_micros().wrapping_sub(start) < ms * 1_000 {
        wdt_feed(&unsafe { pac::Wdt::steal() });
        core::hint::spin_loop();
    }
}

fn block_on<F: core::future::Future>(mut future: F) -> F::Output {
    let mut future = unsafe { core::pin::Pin::new_unchecked(&mut future) };
    let waker = core::task::Waker::noop();
    let mut cx = core::task::Context::from_waker(waker);
    loop {
        if let core::task::Poll::Ready(v) = future.as_mut().poll(&mut cx) {
            return v;
        }
        wdt_feed(&unsafe { pac::Wdt::steal() });
        core::hint::spin_loop();
    }
}

fn draw(oled: &mut Ssd1306<I2c2>, l0: &[u8], l1: &str, l2: &str) {
    oled.clear();
    oled.draw_str(0, 0, l0);
    let mut b = heapless::String::<21>::new();
    b.clear();
    let _ = write!(b, "{l1}");
    oled.draw_str(0, 2, b.as_bytes());
    b.clear();
    let _ = write!(b, "{l2}");
    oled.draw_str(0, 4, b.as_bytes());
    let _ = block_on(oled.flush());
}

fn fade(
    oled: &mut Ssd1306<I2c2>,
    uart: &mut Uart2,
    pwm: &Pwm,
    ch: Channel,
    pin: &str,
    map: &str,
) {
    let period: u32 = 1000; // 1 kHz with prescaler 25 (1 MHz tick)
    let mut duty: i32 = 0;
    let mut dir: i32 = 2;
    for _ in 0..200 {
        let d = (period as i32 * duty / 100) as u32;
        pwm.set_duty_ticks(ch, d, period);
        if duty % 25 == 0 {
            let mut l2 = heapless::String::<21>::new();
            let _ = write!(l2, "duty {:>3}% 1kHz", duty);
            draw(oled, b"BK7238 PWM", pin, l2.as_str());
        }
        delay_ms(20);
        duty += dir;
        if duty >= 100 {
            duty = 100;
            dir = -2;
        }
        if duty <= 0 {
            duty = 0;
            dir = 2;
        }
    }
    let _ = writeln!(uart, "{pin} {map} fade ok");
}

#[unsafe(no_mangle)]
pub extern "C" fn main() -> ! {
    let per = unsafe { pac::Peripherals::steal() };
    timer_init(&per.icu, &per.timer);
    wdt_feed(&per.wdt);

    let _tx = Pin::<0>::new().into_uart2_tx();
    let _rx = Pin::<1>::new().into_uart2_rx();
    uart_clocks(&per.icu);
    let mut uart = Uart2::new(per.uart2, 115_200);
    let _ = writeln!(uart, "Hasard BK7238 pwm_oled");

    let _scl = Pin::<24>::new().into_i2c2_scl();
    let _sda = Pin::<26>::new().into_i2c2_sda();
    i2c_clocks(&per.icu);
    let i2c = I2c2::new(per.i2c2, 400_000);
    let mut oled = Ssd1306::new(i2c, 0x3C);
    while block_on(oled.init()).is_err() {
        wdt_feed(&unsafe { pac::Wdt::steal() });
        delay_ms(200);
    }

    // Keep XH-WB3S internal LED (P6, active-low) off while demoing external pins.
    let _p6_off = Pin::<6>::new().into_output(true);

    loop {
        // P7 = PWM1 (XH-WB3S): func 0, PWM group 0, CH1, mode 1.
        Pwm::disable_all(unsafe { &pac::Pwm::steal() });
        let _p7 = Pin::<7>::new().into_function(0);
        let pwm0 = Pwm::new(unsafe { pac::Pwm::steal() }, &unsafe { pac::Icu::steal() }, Group::Pwm0);
        pwm0.set_prescaler(25);
        draw(&mut oled, b"BK7238 PWM", "P7 PWM1 f0", "G0 C1 m1");
        fade(&mut oled, &mut uart, &pwm0, Channel::Ch1, "P7 PWM1 f0", "G0C1m1");

        // P8 = PWM2 (XH-WB3S): func 0, PWM group 1, CH0, mode 1.
        Pwm::disable_all(unsafe { &pac::Pwm::steal() });
        let _p8 = Pin::<8>::new().into_function(0);
        let pwm1 = Pwm::new(unsafe { pac::Pwm::steal() }, &unsafe { pac::Icu::steal() }, Group::Pwm1);
        pwm1.set_prescaler(25);
        draw(&mut oled, b"BK7238 PWM", "P8 PWM2 f0", "G1 C0 m1");
        fade(&mut oled, &mut uart, &pwm1, Channel::Ch0, "P8 PWM2 f0", "G1C0m1");

        // P9 = PWM3 (XH-WB3S): func 0, PWM group 1, CH1, mode 1.
        Pwm::disable_all(unsafe { &pac::Pwm::steal() });
        let _p9 = Pin::<9>::new().into_function(0);
        let pwm1b = Pwm::new(unsafe { pac::Pwm::steal() }, &unsafe { pac::Icu::steal() }, Group::Pwm1);
        pwm1b.set_prescaler(25);
        draw(&mut oled, b"BK7238 PWM", "P9 PWM3 f0", "G1 C1 m1");
        fade(&mut oled, &mut uart, &pwm1b, Channel::Ch1, "P9 PWM3 f0", "G1C1m1");
    }
}

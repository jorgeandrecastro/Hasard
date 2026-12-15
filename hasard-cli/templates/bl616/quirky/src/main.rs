#![no_std]
#![no_main]

use core::cell::RefCell;
use core::future::Future;
use core::pin::pin;
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use core::task::{Context, Poll, Waker};

use embedded_sprites_macro::include_png_as_rgb565_sized;
use hasard_bl61x_hal::i2c::{Config, I2c0};
use hasard_bl61x_hal::interrupt::{ExternalInterrupt, Priority};
use hasard_bl61x_hal::time::{khz, mhz};
use hasard_bl61x_hal::{entry, pac};
use hasard_ssd1306::Ssd1306;
use hasard_ssd1306_sprites::{SpriteConfig, SpriteDrawExt, convert_rgb565};
use hasard_time::Timer;
use hasard_time_driver::{Driver, time_driver_impl};
use panic_halt as _;

static QUIRKY: (u32, u32, [u16; 4096]) = include_png_as_rgb565_sized!("assets/quirky.png");

const QUIRKY_BUF_LEN: usize = 64_usize.div_ceil(8) * 64;
const XTAL_HZ: u32 = 40_000_000;
const TICK_HZ: u32 = 1_000_000;
const TIMER_CLKSRC_XTAL: u8 = 3;

fn timer() -> pac::Timer {
    unsafe { pac::Timer::steal() }
}

struct Bl616TimeDriver;

time_driver_impl!(static TIME_DRIVER: Bl616TimeDriver = Bl616TimeDriver);

static LAST_TICKS: AtomicU32 = AtomicU32::new(0);
static HIGH_TICKS: AtomicU32 = AtomicU32::new(0);
static TIME_LOCK: AtomicBool = AtomicBool::new(false);

/// Waker parked by the latest `schedule_wake` call, woken by the
/// TIMER0 compare handler below.
static WAKE_WAKER: critical_section::Mutex<RefCell<Option<Waker>>> =
    critical_section::Mutex::new(RefCell::new(None));
static WAKE_BOUND: AtomicBool = AtomicBool::new(false);

extern "C" fn timer0_wake_handler() {
    let t = timer();
    t.timer_ticr0().write(|w| w.timer_tclr0_0().set_bit());
    t.timer_tier0().modify(|_, w| w.timer_tier0_0().clear_bit());
    let waker = critical_section::with(|cs| WAKE_WAKER.borrow(cs).borrow_mut().take());
    if let Some(waker) = waker {
        waker.wake();
    }
}

impl Driver for Bl616TimeDriver {
    fn now(&self) -> u64 {
        while TIME_LOCK
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            core::hint::spin_loop();
        }

        let low = timer().timer_tcr0().read().timer_tcr0_cnt().bits();
        let last = LAST_TICKS.load(Ordering::Relaxed);
        let mut high = HIGH_TICKS.load(Ordering::Relaxed);
        if low < last {
            high = high.wrapping_add(1);
            HIGH_TICKS.store(high, Ordering::Relaxed);
        }
        LAST_TICKS.store(low, Ordering::Relaxed);
        TIME_LOCK.store(false, Ordering::Release);

        (u64::from(high) << 32) | u64::from(low)
    }

    fn schedule_wake(&self, at: u64, waker: &Waker) {
        if at <= self.now().saturating_add(2) {
            waker.wake_by_ref();
            return;
        }
        critical_section::with(|cs| {
            *WAKE_WAKER.borrow(cs).borrow_mut() = Some(waker.clone());
        });
        if !WAKE_BOUND.swap(true, Ordering::SeqCst) {
            hasard_bl61x_hal::interrupt::bind(
                ExternalInterrupt::TIMER0_CH0,
                timer0_wake_handler,
                Priority::DEFAULT,
            );
        }
        let t = timer();
        t.timer_ticr0().write(|w| w.timer_tclr0_0().set_bit());
        // SDK convention: program compare-2 so the match lands on `at`.
        t.timer_tmr0_0()
            .write(|w| unsafe { w.timer_tmr0_0().bits((at as u32).wrapping_sub(2)) });
        t.timer_tier0().modify(|_, w| w.timer_tier0_0().set_bit());
    }
}

fn init_time_driver(glb: &pac::Glb) {
    glb.cgen_cfg1().modify(|_, w| w.cgen_s1a_timer().set_bit());

    let timer = timer();
    timer.timer_tcer().modify(|_, w| w.timer0_en().clear_bit());
    timer
        .timer_tccr()
        .modify(|_, w| unsafe { w.timer_cs_0().bits(TIMER_CLKSRC_XTAL) });
    timer
        .timer_tcdr()
        .modify(|_, w| unsafe { w.timer_tcdr0().bits((XTAL_HZ / TICK_HZ - 1) as u8) });
    timer.timer_tcmr().modify(|_, w| w.timer0_mode().set_bit());
    timer
        .timer_tmr0_0()
        .write(|w| unsafe { w.timer_tmr0_0().bits(u32::MAX) });
    timer
        .timer_tmr0_1()
        .write(|w| unsafe { w.timer_tmr0_1().bits(u32::MAX) });
    timer
        .timer_tmr0_2()
        .write(|w| unsafe { w.timer_tmr0_2().bits(u32::MAX) });
    timer.timer_tcer().modify(|_, w| w.timer0_en().set_bit());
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

async fn show_quirky(oled: &mut Ssd1306<I2c0>) -> Result<(), hasard_bl61x_hal::i2c::Error> {
    oled.init().await?;

    let (width, height, pixels) = &QUIRKY;
    let mut bits = [0u8; QUIRKY_BUF_LEN];
    let mut mask = [0u8; QUIRKY_BUF_LEN];
    let sprite = convert_rgb565(
        pixels,
        *width as usize,
        *height as usize,
        &mut bits,
        &mut mask,
        SpriteConfig {
            threshold: 128,
            invert: false,
            chroma_key: None,
        },
    )
    .expect("Quirky sprite buffers are too small");

    let mut bits_inv = [0u8; QUIRKY_BUF_LEN];
    let mut mask_inv = [0u8; QUIRKY_BUF_LEN];
    let sprite_inv = convert_rgb565(
        pixels,
        *width as usize,
        *height as usize,
        &mut bits_inv,
        &mut mask_inv,
        SpriteConfig {
            threshold: 128,
            invert: true,
            chroma_key: None,
        },
    )
    .expect("Quirky sprite buffers are too small");

    // Proof-of-life for the interrupt-driven path: cycle through three
    // screens forever — Quirky, "Hello Hasard!!", inverted Quirky — with
    // a running counter on every screen. Each 200 ms step is a full
    // SSD1306 flush over I2C0 (with `i2c-irq`, every wait parks on the
    // CLIC line), so a frozen counter / black screen means the IRQ
    // path no longer holds up.
    let mut counter: u32 = 0;
    loop {
        oled.clear();
        match counter % 3 {
            0 => oled.draw_sprite(&sprite, 32, 0),
            1 => {
                oled.draw_str(22, 3, b"Hello Hasard!!");
            }
            _ => oled.draw_sprite(&sprite_inv, 32, 0),
        }
        oled.draw_i16(0, 0, (counter % 100_000) as i16);
        oled.flush().await?;
        counter = counter.wrapping_add(1);
        Timer::after_millis(200).await;
    }
}

#[entry]
fn main() -> ! {
    let peripherals = pac::Peripherals::take().expect("peripherals already taken");
    init_time_driver(&peripherals.glb);

    let i2c = I2c0::new(
        peripherals.i2c0,
        peripherals.glb,
        Config::new(mhz(40)).frequency(khz(100)),
    )
    .expect("I2C0 configuration is valid");
    let mut oled = Ssd1306::new(i2c, 0x3C);

    if block_on(show_quirky(&mut oled)).is_err() {
        loop {
            core::hint::spin_loop();
        }
    }

    loop {
        core::hint::spin_loop();
    }
}

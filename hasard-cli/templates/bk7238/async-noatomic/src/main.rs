#![no_std]
#![no_main]
#![feature(type_alias_impl_trait)]

use core::fmt::Write as _;
use core::pin::Pin;

use embedded_sprites_macro::include_png_as_rgb565_sized;
use hasard_bk7238_hal::gpio::Pin as GpioPin;
use hasard_bk7238_hal::i2c::{enable_clocks as i2c_clocks, I2c2};
use hasard_bk7238_hal::interrupt;
use hasard_bk7238_hal::pac;
use hasard_bk7238_hal::pwm::{Channel, Group, Pwm};
use hasard_bk7238_hal::time_driver::{init as timer_init, TimerDriver};
use hasard_bk7238_hal::uart::{enable_clocks as uart_clocks, Uart2};
use hasard_bk7238_hal::wdt::feed as wdt_feed;
use hasard_executor_noatomic::{Executor, Spawner};
use hasard_ssd1306::Ssd1306;
use hasard_ssd1306_sprites::{convert_rgb565, SpriteConfig, SpriteDrawExt};
use hasard_time::Timer;
use hasard_time_driver::time_driver_impl;
use panic_halt as _;

static QUIRKY: (u32, u32, [u16; 4096]) = include_png_as_rgb565_sized!("assets/quirky.png");
const QUIRKY_BUF_LEN: usize = 64_usize.div_ceil(8) * 64;

time_driver_impl!(static TIME_DRIVER: TimerDriver = TimerDriver);
static mut EXECUTOR: Executor = Executor::new();
type OledFut = impl core::future::Future<Output = ()>;
type PwmFut = impl core::future::Future<Output = ()>;
static mut OLED_FUT: core::mem::MaybeUninit<OledFut> = core::mem::MaybeUninit::uninit();
static mut PWM_FUT: core::mem::MaybeUninit<PwmFut> = core::mem::MaybeUninit::uninit();

async fn oled_task(mut oled: Ssd1306<I2c2>, mut uart: Uart2) {
    let _ = writeln!(uart, "stage=oled");
    while oled.init().await.is_err() {
        let _ = writeln!(uart, "oled-err");
        Timer::after_millis(200).await;
    }
    let _ = writeln!(uart, "stage=oled-ok");

    let (width, height, pixels) = &QUIRKY;
    let mut bits = [0u8; QUIRKY_BUF_LEN];
    let mut mask = [0u8; QUIRKY_BUF_LEN];
    let sprite = convert_rgb565(
        pixels,
        *width as usize,
        *height as usize,
        &mut bits,
        &mut mask,
        SpriteConfig { threshold: 128, invert: false, chroma_key: None },
    )
    .expect("sprite");

    let mut bits_inv = [0u8; QUIRKY_BUF_LEN];
    let mut mask_inv = [0u8; QUIRKY_BUF_LEN];
    let sprite_inv = convert_rgb565(
        pixels,
        *width as usize,
        *height as usize,
        &mut bits_inv,
        &mut mask_inv,
        SpriteConfig { threshold: 128, invert: true, chroma_key: None },
    )
    .expect("sprite");

    let mut n: u32 = 0;
    loop {
        wdt_feed(&unsafe { pac::Wdt::steal() });
        let _ = writeln!(uart, "tick={n}");
        oled.clear();
        match n % 3 {
            0 => oled.draw_sprite(&sprite, 32, 0),
            1 => { oled.draw_str(14, 3, b"Hello Hasard!!"); }
            _ => oled.draw_sprite(&sprite_inv, 32, 0),
        }
        let mut b = [b' '; 16];
        b[..5].copy_from_slice(b"tick ");
        let mut v = n;
        for i in (5..11).rev() { b[i] = b'0' + (v % 10) as u8; v /= 10; }
        let mut s = 5usize;
        while s < 10 && b[s] == b'0' { s += 1; }
        if s > 5 { for j in 5..s { b[j] = b' '; } }
        oled.draw_str(0, 0, &b[..11]);
        let _ = oled.flush().await;
        n = n.wrapping_add(1);
        Timer::after_millis(700).await;
    }
}

async fn pwm_task() {
    // External LED on P7: PWM1 (func0, group0, ch1, mode1), 1kHz fade.
    Pwm::disable_all(unsafe { &pac::Pwm::steal() });
    let _p7 = GpioPin::<7>::new().into_function(0);
    let pwm0 = Pwm::new(unsafe { pac::Pwm::steal() }, &unsafe { pac::Icu::steal() }, Group::Pwm0);
    pwm0.set_prescaler(25);
    let period: u32 = 1000;
    let mut duty: i32 = 0;
    let mut dir: i32 = 5;
    loop {
        let d = (period as i32 * duty / 100) as u32;
        pwm0.set_duty_ticks(Channel::Ch1, d, period);
        duty += dir;
        if duty >= 100 { duty = 100; dir = -5; }
        if duty <= 0 { duty = 0; dir = 5; }
        Timer::after_millis(40).await;
    }
}

#[define_opaque(OledFut)]
fn oled_future(oled: Ssd1306<I2c2>, uart: Uart2) -> OledFut { async move { oled_task(oled, uart).await } }
#[define_opaque(PwmFut)]
fn pwm_future() -> PwmFut { async move { pwm_task().await } }

#[unsafe(no_mangle)]
pub extern "C" fn main() -> ! {
    let per = unsafe { pac::Peripherals::steal() };
    timer_init(&per.icu, &per.timer);
    wdt_feed(&per.wdt);

    let _tx = GpioPin::<0>::new().into_uart2_tx();
    let _rx = GpioPin::<1>::new().into_uart2_rx();
    uart_clocks(&per.icu);
    let mut uart = Uart2::new(per.uart2, 115_200);
    let _ = writeln!(uart, "stage=boot");

    let _scl = GpioPin::<24>::new().into_i2c2_scl();
    let _sda = GpioPin::<26>::new().into_i2c2_sda();
    i2c_clocks(&per.icu);
    let i2c = I2c2::new(per.i2c2, 400_000);
    let oled = Ssd1306::new(i2c, 0x3C);

    interrupt::unmask_irq();
    let _ = writeln!(uart, "stage=run");
    unsafe {
        let oled_slot = (*core::ptr::addr_of_mut!(OLED_FUT)).write(oled_future(oled, uart));
        let pwm_slot = (*core::ptr::addr_of_mut!(PWM_FUT)).write(pwm_future());
        let oled_pin: Pin<&'static mut dyn core::future::Future<Output = ()>> = Pin::new_unchecked(oled_slot);
        let pwm_pin: Pin<&'static mut dyn core::future::Future<Output = ()>> = Pin::new_unchecked(pwm_slot);
        let exec = &*core::ptr::addr_of!(EXECUTOR);
        exec.run_with_idle(|sp: Spawner| {
            sp.spawn_static(0, oled_pin);
            sp.spawn_static(1, pwm_pin);
        }, || { wdt_feed(&pac::Wdt::steal()); });
    }
}

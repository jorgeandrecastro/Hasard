#![no_std]
#![no_main]

//! Async TIMER2 wake and TIMER1 periodic callback on BK7238.
//!
//! The main task awaits `hasard_time::Timer::after_millis(500)` using a
//! `block_on` that stops polling until the Waker is called. TIMER2 is
//! armed as a one-shot alarm by `hasard-bk7238-hal`'s time driver and
//! its IRQ wakes the task; TIMER1 independently increments a counter
//! once per second through the shared `IRQ_TIMER` dispatcher. The
//! onboard LED toggles on every async beat and UART2 logs both values.
//!
//! Board wiring (NiceMCU XH-WB3S): logs on UART2 P0 TX / P1 RX at
//! 115200 8N1, onboard LED on P6.
//!
//! Build (Tier-3 target, nightly + build-std):
//! `cargo +nightly build -Z build-std=core --target thumbv5te-none-eabi --features critical-section-impl,time-driver --example async_tick --release`

use core::cell::UnsafeCell;
use core::fmt::Write as _;
use core::future::Future;
use core::pin::pin;
use core::sync::atomic::{compiler_fence, Ordering};
use core::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

use hasard_bk7238_hal::gpio::Pin;
use hasard_bk7238_hal::i2c::{enable_clocks as i2c_clocks, I2c2};
use hasard_bk7238_hal::interrupt;
use hasard_bk7238_hal::pac;
use hasard_bk7238_hal::time_driver::{init as timer_init, TimerDriver};
use hasard_bk7238_hal::timer::{self, Channel};
use hasard_bk7238_hal::uart::{enable_clocks as uart_clocks, Uart2};
use hasard_bk7238_hal::wdt::feed as wdt_feed;
use hasard_ssd1306::Ssd1306;
use hasard_time::Timer;
use hasard_time_driver::time_driver_impl;
use panic_halt as _;

time_driver_impl!(static TIME_DRIVER: TimerDriver = TimerDriver);

struct Tick(UnsafeCell<u32>);
unsafe impl Sync for Tick {}
static TICKS: Tick = Tick(UnsafeCell::new(0));

fn on_timer_irq() {
    unsafe {
        let p = TICKS.0.get();
        *p = (*p).wrapping_add(1);
    }
}

fn ticks() -> u32 {
    let irq = interrupt::save_irq_state();
    compiler_fence(Ordering::SeqCst);
    let v = unsafe { *TICKS.0.get() };
    compiler_fence(Ordering::SeqCst);
    interrupt::restore_irq_state(irq);
    v
}

struct WakeFlag(UnsafeCell<bool>);
unsafe impl Sync for WakeFlag {}
static WAKE_FLAG: WakeFlag = WakeFlag(UnsafeCell::new(false));

impl WakeFlag {
    fn set(&self) {
        let irq = interrupt::save_irq_state();
        compiler_fence(Ordering::SeqCst);
        unsafe { *self.0.get() = true };
        compiler_fence(Ordering::SeqCst);
        interrupt::restore_irq_state(irq);
    }

    fn take(&self) -> bool {
        let irq = interrupt::save_irq_state();
        compiler_fence(Ordering::SeqCst);
        let woke = unsafe { *self.0.get() };
        unsafe { *self.0.get() = false };
        compiler_fence(Ordering::SeqCst);
        interrupt::restore_irq_state(irq);
        woke
    }
}

unsafe fn waker_clone(ptr: *const ()) -> RawWaker {
    RawWaker::new(ptr, &WAKER_VTABLE)
}

unsafe fn waker_wake(ptr: *const ()) {
    unsafe { (*(ptr as *const WakeFlag)).set() };
}

unsafe fn waker_wake_by_ref(ptr: *const ()) {
    unsafe { (*(ptr as *const WakeFlag)).set() };
}

unsafe fn waker_drop(_ptr: *const ()) {}

static WAKER_VTABLE: RawWakerVTable = RawWakerVTable::new(waker_clone, waker_wake, waker_wake_by_ref, waker_drop);

fn block_on<F: Future>(future: F) -> F::Output {
    WAKE_FLAG.take();
    let mut future = pin!(future);
    let raw = RawWaker::new(&WAKE_FLAG as *const WakeFlag as *const (), &WAKER_VTABLE);
    let waker = unsafe { Waker::from_raw(raw) };
    let mut context = Context::from_waker(&waker);
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
        while !WAKE_FLAG.take() {
            core::hint::spin_loop();
        }
    }
}

fn draw_status(oled: &mut Ssd1306<I2c2>, beat: u32, tk: u32) {
    let mut b = heapless::String::<21>::new();
    oled.clear();
    oled.draw_str(0, 0, b"BK7238 ASYNC");
    let _ = write!(b, "beat {:>5}", beat);
    oled.draw_str(0, 2, b.as_bytes());
    b.clear();
    let _ = write!(b, "tk1s {:>5}", tk);
    oled.draw_str(0, 4, b.as_bytes());
}

async fn run(mut oled: Ssd1306<I2c2>, mut uart: Uart2) {
    let _ = writeln!(uart, "Hasard BK7238 async-tick boot");
    let mut led = Pin::<6>::new().into_output(false);
    let mut led_high = false;

    while oled.init().await.is_err() {
        wdt_feed(&unsafe { pac::Wdt::steal() });
        Timer::after_millis(200).await;
    }
    draw_status(&mut oled, 0, 0);
    let _ = oled.flush().await;

    let mut beat = 0u32;
    let mut last_ticks = 0u32;
    loop {
        Timer::after_millis(500).await;
        wdt_feed(&unsafe { pac::Wdt::steal() });
        beat = beat.wrapping_add(1);
        let tk = ticks();
        led_high = !led_high;
        let _ = if led_high { led.set_high() } else { led.set_low() };
        if tk != last_ticks || (beat & 1) == 0 {
            last_ticks = tk;
            let _ = writeln!(uart, "async beat={beat} timer1_ticks={tk}");
        }
        draw_status(&mut oled, beat, tk);
        let _ = oled.flush().await;
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn main() -> ! {
    let per = unsafe { pac::Peripherals::steal() };

    timer_init(&per.icu, &per.timer);
    wdt_feed(&per.wdt);
    timer::start_periodic(Channel::Timer1, timer::TIMER_CLOCK_HZ, on_timer_irq).unwrap();

    let _tx = Pin::<0>::new().into_uart2_tx();
    let _rx = Pin::<1>::new().into_uart2_rx();
    uart_clocks(&per.icu);
    let uart = Uart2::new(per.uart2, 115_200);

    let _scl = Pin::<24>::new().into_i2c2_scl();
    let _sda = Pin::<26>::new().into_i2c2_sda();
    i2c_clocks(&per.icu);
    let i2c = I2c2::new(per.i2c2, 400_000);
    let oled = Ssd1306::new(i2c, 0x3C);

    interrupt::unmask_irq();
    block_on(run(oled, uart));

    loop {
        core::hint::spin_loop();
    }
}

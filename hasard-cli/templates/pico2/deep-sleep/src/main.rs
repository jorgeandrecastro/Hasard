#![no_std]
#![no_main]

use core::fmt::Write as _;

use hasard_executor::Spawner;
use hasard_rp as hal;
use hasard_rp::aon_timer::{self, AlarmWakeMode, AonTimer, ClockSource};
use hasard_rp::bind_interrupts;
use hasard_rp::dormant::{self, DormantConfig, WakeSource};
use hasard_rp::gpio::{Input, Level, Output, Pull};
use hasard_rp::i2c;
use hasard_rp::peripherals::I2C0;
use hasard_rp::time::Hertz;
use hasard_ssd1306::Ssd1306;
use hasard_time::{Duration, Timer};
use panic_halt as _;
use rp2350_riscv_linker as _;

bind_interrupts!(struct Irqs {
    I2C0_IRQ => i2c::InterruptHandler<I2C0>;
    POWMAN_IRQ_TIMER => aon_timer::InterruptHandler;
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

fn blink(led: &mut Output<'static>, n: u8, on_ms: u64, off_ms: u64) {
    let mut i = 0;
    while i < n {
        led.set_high();
        cortex_delay_ms(on_ms);
        led.set_low();
        cortex_delay_ms(off_ms);
        i += 1;
    }
}

fn cortex_delay_ms(ms: u64) {
    // crude busy delay (good enough for markers before timer setup)
    let mut n = (ms as u32).saturating_mul(8_000);
    while n != 0 {
        core::hint::spin_loop();
        n -= 1;
    }
}

fn wake_name(src: WakeSource) -> &'static str {
    match src {
        WakeSource::ChipReset => "reset",
        WakeSource::Gpio(_) => "gpio",
        WakeSource::Coresight => "coresight",
        WakeSource::Alarm => "alarm",
        WakeSource::Other(_) => "other",
    }
}

#[hasard_executor::main(executor = "hasard_rp::executor::Executor", entry = "riscv_rt::entry")]
async fn main(_spawner: Spawner) {
    let p = hal::init(Default::default());
    let mut led = Output::new(p.PIN_25, Level::Low);

    let wake_raw = dormant::last_swcore_pwrup_source();
    let wake = dormant::last_swcore_wake_source();
    let pwrup_req = dormant::current_pwrup_req();

    // LED marker: 1=reset/other, 2=gpio, 3=alarm.
    match wake {
        WakeSource::Alarm => blink(&mut led, 3, 120, 120),
        WakeSource::Gpio(_) => blink(&mut led, 2, 120, 120),
        _ => blink(&mut led, 1, 300, 150),
    }

    // GPIO wake input: GPIO14 pull-up, wake on falling edge (connect to GND).
    let btn = Input::new(p.PIN_14, Pull::Up);
    let gpio14_low = btn.is_low();
    let _gpio_wake = dormant::GpioWake::configure_gpio(
        0,
        14,
        dormant::WakeDirection::LowFalling,
        dormant::WakeMode::Edge,
    );

    // OLED debug display.
    let mut config = i2c::Config::default();
    config.frequency = Hertz(100_000);
    let mut i2c = i2c::I2c::new(p.I2C0, p.PIN_5, p.PIN_4, Irqs, config);
    let addr = if i2c.write(0x3Cu8, &[0x00]).await.is_ok() {
        0x3C
    } else {
        0x3D
    };
    let mut oled = Ssd1306::new(i2c, addr);
    while oled.init().await.is_err() {
        Timer::after(Duration::from_millis(100)).await;
    }

    let mut line = LineBuf::new();
    oled.clear();
    let _ = oled.draw_str(0, 0, b"DEEP SLEEP DEBUG");
    line.clear();
    let _ = write!(&mut line, "wake raw={} {}", wake_raw, wake_name(wake));
    let _ = oled.draw_str(0, 2, line.as_str().as_bytes());
    line.clear();
    let _ = write!(
        &mut line,
        "req={} gpio14={}",
        pwrup_req,
        if gpio14_low { "LOW" } else { "HIGH" }
    );
    let _ = oled.draw_str(0, 3, line.as_str().as_bytes());
    let _ = oled.draw_str(0, 5, b"GPIO14->GND = wake");
    let _ = oled.draw_str(0, 6, b"or alarm in 5s");
    let _ = oled.flush().await;

    // Keep info visible before entering dormant.
    Timer::after(Duration::from_secs(2)).await;

    // Configure AON timer dormant wake (LPOSC required for DORMANT).
    let mut timer = AonTimer::new(
        p.POWMAN,
        Irqs,
        aon_timer::Config {
            clock_source: ClockSource::Lposc,
            clock_freq_khz: 32,
            alarm_wake_mode: AlarmWakeMode::DormantOnly,
        },
    );
    if timer.is_running() {
        timer.stop();
    }
    timer.set_counter(0);
    timer.start();
    let _ = timer.set_alarm_after(Duration::from_secs(5));

    oled.clear();
    let _ = oled.draw_str(0, 0, b"DORMANT now...");
    line.clear();
    let _ = write!(&mut line, "last raw={} {}", wake_raw, wake_name(wake));
    let _ = oled.draw_str(0, 2, line.as_str().as_bytes());
    let _ = oled.draw_str(0, 4, b"wake: GPIO14/GND");
    let _ = oled.draw_str(0, 5, b"or 5s alarm");
    let _ = oled.flush().await;
    Timer::after(Duration::from_millis(200)).await;

    match dormant::go_dormant(DormantConfig::default()) {
        Ok(never) => match never {},
        Err(_e) => {
            oled.clear();
            let _ = oled.draw_str(0, 0, b"DORMANT REFUSED");
            let _ = oled.draw_str(0, 2, b"no wake source");
            let _ = oled.flush().await;
            loop {
                led.toggle();
                Timer::after(Duration::from_millis(200)).await;
            }
        }
    }
}

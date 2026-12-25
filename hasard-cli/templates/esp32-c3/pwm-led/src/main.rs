//! LEDC PWM fade on GPIO8 (ESP32-C3 onboard LED).

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_println::println;
use hasard_esp32_c3_hal as hal;
use hasard_esp32_c3_hal::ledc::{Channel, Duty, Ledc, Timer, TimerConfig};
use hasard_time::Timer as Delay;

esp_bootloader_esp_idf::esp_app_desc!();

#[hasard_executor::main(entry = "esp_riscv_rt::entry")]
async fn main(_spawner: hasard_executor::Spawner) {
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    hal::time_driver::init();

    let mut ledc = Ledc::new().expect("ledc");
    ledc.configure_timer(
        Timer::Timer0,
        TimerConfig::new().frequency_hz(5_000).duty(Duty::Bits10),
    )
    .expect("timer");
    ledc.configure_channel(Channel::Ch0, 8, Timer::Timer0)
        .expect("channel");

    println!("LEDC PWM fade on GPIO8");
    let mut pct: u8 = 0;
    let mut up = true;
    loop {
        ledc.set_duty_percent(Channel::Ch0, pct).expect("duty");
        if pct % 10 == 0 {
            println!("duty = {pct}%");
        }
        if up {
            if pct >= 100 { up = false; } else { pct += 1; }
        } else if pct == 0 {
            up = true;
        } else {
            pct -= 1;
        }
        Delay::after_millis(15).await;
    }
}

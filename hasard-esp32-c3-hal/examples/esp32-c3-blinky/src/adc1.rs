//! ADC1 one-shot demo: reads GPIO0 and prints raw + millivolt estimates.
//!
//! Wiring: a potentiometer between 3V3 and GND, wiper to GPIO0, works and
//! shows the reading sweeping 0..2600 mV as you turn it. A fixed voltage on
//! GPIO0 (0..3.3 V, 11 dB attenuation) works too.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_println::println;
use hasard_esp32_c3_hal as hal;
use hasard_esp32_c3_hal::adc::{Adc, Channel, Config};
use hasard_time::Timer;

esp_bootloader_esp_idf::esp_app_desc!();

#[hasard_executor::main(entry = "esp_riscv_rt::entry")]
async fn main(_spawner: hasard_executor::Spawner) {
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    hal::time_driver::init();

    hal::adc::configure_analog_pin(0).expect("GPIO0 is ADC1_CH0");
    let mut adc = Adc::new(Config::default()).expect("ADC1 free");

    let mut led = hal::gpio::Pin::<8>::new();
    led.set_as_output();

    let mut toggle = false;
    loop {
        toggle = !toggle;
        if toggle {
            led.set_low();
        } else {
            led.set_high();
        }

        match adc.read_raw(Channel::Gpio0) {
            Ok(raw) => println!("GPIO0 raw = {raw:4} (blocking)"),
            Err(e) => println!("GPIO0 read error: {e:?}"),
        }
        match adc.read_mv_async(Channel::Gpio0).await {
            Ok(mv) => println!("GPIO0 ~= {mv} mV (async, uncalibrated)"),
            Err(e) => println!("GPIO0 async error: {e:?}"),
        }

        Timer::after_millis(500).await;
    }
}

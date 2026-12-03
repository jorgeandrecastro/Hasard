#![no_std]
#![no_main]

use core::cell::{Cell, RefCell};
use core::fmt::{self, Write};
use embedded_hal_async::i2c::{ErrorType, I2c, Operation};
use esp_backtrace as _;
use esp_println::println;
use hazard3_esp32_c3_hal as hal;
use hazard3_ssd1306::Ssd1306;
use hazard3_time::{Duration, Timer};
use Hazard3_bmp280::{Bmp280, Bmp280Address, Bmp280Config, Bmp280Error};

esp_bootloader_esp_idf::esp_app_desc!();

struct LineBuf<const N: usize> {
    buf: [u8; N],
    len: usize,
}

impl<const N: usize> LineBuf<N> {
    const fn new() -> Self {
        Self {
            buf: [0; N],
            len: 0,
        }
    }

    fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("?")
    }
}

impl<const N: usize> Write for LineBuf<N> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let bytes = s.as_bytes();
        let avail = N.saturating_sub(self.len);
        let take = bytes.len().min(avail);
        self.buf[self.len..self.len + take].copy_from_slice(&bytes[..take]);
        self.len += take;
        Ok(())
    }
}

struct AsyncBusLock<T> {
    locked: Cell<bool>,
    inner: RefCell<T>,
}

impl<T> AsyncBusLock<T> {
    fn new(val: T) -> Self {
        Self {
            locked: Cell::new(false),
            inner: RefCell::new(val),
        }
    }

    async fn acquire(&self) -> BusGuard<'_, T> {
        while self.locked.get() {
            Timer::after(Duration::from_micros(200)).await;
        }
        self.locked.set(true);
        BusGuard { lock: self }
    }
}

struct BusGuard<'a, T> {
    lock: &'a AsyncBusLock<T>,
}

impl<T> Drop for BusGuard<'_, T> {
    fn drop(&mut self) {
        self.lock.locked.set(false);
    }
}

struct SharedI2c<'a, T> {
    bus: &'a AsyncBusLock<T>,
}

impl<T: ErrorType> ErrorType for SharedI2c<'_, T> {
    type Error = T::Error;
}

impl<T: I2c> I2c for SharedI2c<'_, T> {
    async fn transaction(
        &mut self,
        address: u8,
        operations: &mut [Operation<'_>],
    ) -> Result<(), Self::Error> {
        let _guard = self.bus.acquire().await;
        let mut bus = self.bus.inner.borrow_mut();
        bus.transaction(address, operations).await
    }
}

#[hazard3_executor::task]
async fn blink_led() {
    let mut led = hal::gpio::Pin::<8>::new();
    led.set_as_output();

    loop {
        led.set_high();
        Timer::after(Duration::from_millis(500)).await;
        led.set_low();
        Timer::after(Duration::from_millis(500)).await;
    }
}

#[hazard3_executor::main(entry = "esp_riscv_rt::entry")]
async fn main(spawner: hazard3_executor::Spawner) {
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    hal::time_driver::init();

    spawner.spawn(blink_led().expect("démarrage tâche blink_led"));

    let i2c = hal::i2c::I2c0::new(
        5,
        4,
        hal::i2c::Config { frequency: 100_000 },
    )
    .expect("configuration broches I2C invalide");

    let shared_bus = AsyncBusLock::new(i2c);

    let mut oled = Ssd1306::new(SharedI2c { bus: &shared_bus }, 0x3C);
    let _ = oled.init().await;

    let mut bmp = match Bmp280::new(
        SharedI2c { bus: &shared_bus },
        Bmp280Address::Default,
        Bmp280Config::default(),
    )
    .await
    {
        Ok(sensor) => {
            println!("BMP280 initialise");
            Some(sensor)
        }
        Err(err) => {
            match err {
                Bmp280Error::InvalidChipId(id) => println!("BMP280 ID invalide: 0x{:02X}", id),
                Bmp280Error::InvalidCalibration => println!("BMP280 calibration invalide"),
                Bmp280Error::I2c(_) => println!("BMP280 erreur I2C init"),
            }
            None
        }
    };

    loop {
        oled.clear();
        oled.draw_rect(0, 0, 128, 64, true);
        oled.draw_text(8, 1, "Hazard3 ESP32-C3");

        if let Some(sensor) = bmp.as_mut() {
            match sensor.read().await {
                Ok(data) => {
                    let temp_c = data.temperature_cdeg / 100;
                    let temp_frac = (data.temperature_cdeg % 100).abs();
                    let press_pa = data.pressure_pa256 / 256;

                    println!(
                        "Temp: {}.{:02} C | Press: {} Pa",
                        temp_c, temp_frac, press_pa
                    );

                    let mut t_line = LineBuf::<24>::new();
                    let _ = write!(t_line, "T: {}.{:02} C", temp_c, temp_frac);
                    oled.draw_text(8, 3, t_line.as_str());

                    let mut p_line = LineBuf::<24>::new();
                    let _ = write!(p_line, "P: {} Pa", press_pa);
                    oled.draw_text(8, 5, p_line.as_str());
                }
                Err(err) => {
                    match err {
                        Bmp280Error::I2c(_) => println!("BMP280 erreur lecture I2C"),
                        Bmp280Error::InvalidChipId(id) => {
                            println!("BMP280 ID inattendu: 0x{:02X}", id)
                        }
                        Bmp280Error::InvalidCalibration => {
                            println!("BMP280 calibration corrompue")
                        }
                    }
                    oled.draw_text(8, 3, "BMP280 err I2C");
                    oled.draw_text(8, 5, "Retry...");
                }
            }
        } else {
            oled.draw_text(8, 3, "BMP280 absent");
            oled.draw_text(8, 5, "Verifier 0x76/0x77");
        }

        let _ = oled.flush().await;
        Timer::after(Duration::from_secs(1)).await;
    }
}
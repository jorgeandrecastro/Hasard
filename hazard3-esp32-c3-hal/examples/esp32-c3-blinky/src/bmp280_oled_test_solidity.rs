#![no_std]
#![no_main]

//! SSD1306 OLED + BMP280 sensor sharing one I2C bus (SCL = GPIO5, SDA = GPIO4).
//!
//! `I2c0` needs `&mut`, so it is wrapped in a small async lock. Waiting tasks
//! are woken when the bus is released: no polling, no timer.

use core::cell::{Cell, RefCell};
use core::fmt::{self, Write};
use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll, Waker};

use embedded_hal_async::i2c::{ErrorType, I2c, Operation};
use esp_backtrace as _;
use esp_println::println;
use hazard3_esp32_c3_hal as hal;
use hazard3_ssd1306::Ssd1306;
use hazard3_time::{Duration, Timer};
use Hazard3_bmp280::{Bmp280, Bmp280Address, Bmp280Config, Bmp280Error};

esp_bootloader_esp_idf::esp_app_desc!();

/// Maximum number of tasks that can wait for the bus at the same time.
const MAX_WAITERS: usize = 4;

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

/// Async lock for a bus shared between tasks of a single-threaded executor.
struct AsyncBusLock<T> {
    locked: Cell<bool>,
    waiters: RefCell<[Option<Waker>; MAX_WAITERS]>,
    inner: RefCell<T>,
}

impl<T> AsyncBusLock<T> {
    fn new(val: T) -> Self {
        Self {
            locked: Cell::new(false),
            waiters: RefCell::new([None, None, None, None]),
            inner: RefCell::new(val),
        }
    }

    fn acquire(&self) -> Acquire<'_, T> {
        Acquire { lock: self }
    }
}

struct Acquire<'a, T> {
    lock: &'a AsyncBusLock<T>,
}

impl<'a, T> Future for Acquire<'a, T> {
    type Output = BusGuard<'a, T>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let lock = self.lock;
        if !lock.locked.get() {
            lock.locked.set(true);
            return Poll::Ready(BusGuard { lock });
        }

        // Bus busy: register the waker, the guard wakes us when it is released.
        let mut waiters = lock.waiters.borrow_mut();
        let already = waiters.iter().flatten().any(|w| w.will_wake(cx.waker()));
        if !already {
            match waiters.iter_mut().find(|slot| slot.is_none()) {
                Some(slot) => *slot = Some(cx.waker().clone()),
                // Waiter table full: fall back to yielding to the executor.
                None => cx.waker().wake_by_ref(),
            }
        }
        Poll::Pending
    }
}

struct BusGuard<'a, T> {
    lock: &'a AsyncBusLock<T>,
}

impl<T> Drop for BusGuard<'_, T> {
    fn drop(&mut self) {
        self.lock.locked.set(false);
        for slot in self.lock.waiters.borrow_mut().iter_mut() {
            if let Some(waker) = slot.take() {
                waker.wake();
            }
        }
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

macro_rules! log_bmp_error {
    ($ctx:expr, $err:expr) => {
        match $err {
            Bmp280Error::InvalidChipId(id) => {
                println!("BMP280 {}: ID invalide 0x{:02X}", $ctx, id)
            }
            Bmp280Error::InvalidCalibration => println!("BMP280 {}: calibration invalide", $ctx),
            Bmp280Error::I2c(_) => println!("BMP280 {}: erreur I2C", $ctx),
        }
    };
}

/// Software checks for >31B write, merged consecutive reads, address NACK,
/// data NACK / write error, and post-error controller recovery.
async fn run_i2c_edge_checks<B: I2c>(mut i2c: B, oled_addr: u8, bmp_addr: Option<u8>) {
    // 1. Explicit write > 31 bytes (control byte 0x40 + 63 zero data bytes = 64 bytes).
    let mut write_64 = [0u8; 64];
    write_64[0] = 0x40;
    match i2c.transaction(oled_addr, &mut [Operation::Write(&write_64)]).await {
        Ok(()) => println!("I2C test >31B write (64B): OK"),
        Err(e) => println!("I2C test >31B write (64B): err {:?}", e),
    }

    // 2. Merged consecutive reads (ACK on boundary) starting at calibration reg 0x88.
    if let Some(addr) = bmp_addr {
        let reg = [0x88u8];
        let mut part_a = [0u8; 4];
        let mut part_b = [0u8; 4];
        match i2c
            .transaction(
                addr,
                &mut [
                    Operation::Write(&reg),
                    Operation::Read(&mut part_a),
                    Operation::Read(&mut part_b),
                ],
            )
            .await
        {
            Ok(()) => println!(
                "I2C test merged reads (4B + 4B): OK, a[3]={:02X} b[0]={:02X}",
                part_a[3], part_b[0]
            ),
            Err(e) => println!("I2C test merged reads (4B + 4B): err {:?}", e),
        }
    }

    // 3. Address NACK test on an unused bus address (0x5A).
    match i2c.transaction(0x5A, &mut [Operation::Write(&[0x00])]).await {
        Ok(()) => println!("I2C test addr NACK (0x5A): unexpected OK"),
        Err(e) => println!("I2C test addr NACK (0x5A): got {:?}", e),
    }

    // 4. Data NACK / write-error check on an existing device + recovery check.
    if let Some(addr) = bmp_addr {
        // Attempt a write to read-only chip ID register 0xD0.
        match i2c.transaction(addr, &mut [Operation::Write(&[0xD0, 0x00])]).await {
            Ok(()) => println!("I2C test data write (0xD0): OK (no NACK from slave)"),
            Err(e) => println!("I2C test data NACK (0xD0): got {:?}", e),
        }

        // Verify the controller recovers cleanly with a standard chip-ID read (0xD0).
        let mut id = [0u8; 1];
        match i2c
            .transaction(addr, &mut [Operation::Write(&[0xD0]), Operation::Read(&mut id)])
            .await
        {
            Ok(()) => println!("I2C post-NACK recovery read (ID): OK (0x{:02X})", id[0]),
            Err(e) => println!("I2C post-NACK recovery read (ID): err {:?}", e),
        }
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
        hal::i2c::Config::default().frequency(400_000),
    )
    .expect("configuration broches I2C invalide");

    let shared_bus = AsyncBusLock::new(i2c);

    // Change `0x76` to `0x77` if SDO is pulled high, or `None` if BMP280 is not connected.
    run_i2c_edge_checks(SharedI2c { bus: &shared_bus }, 0x3C, Some(0x76)).await;

    let mut oled = Ssd1306::new(SharedI2c { bus: &shared_bus }, 0x3C);
    let mut oled_ready = false;
    let mut bmp = None;

    loop {
        // Both devices are (re)initialised whenever they are missing, so
        // unplugging and replugging them is handled.
        if !oled_ready {
            oled_ready = oled.init().await.is_ok();
            if !oled_ready {
                println!("SSD1306 absent ou NACK");
            }
        }

        if bmp.is_none() {
            match Bmp280::new(
                SharedI2c { bus: &shared_bus },
                Bmp280Address::Default,
                Bmp280Config::default(),
            )
            .await
            {
                Ok(sensor) => {
                    println!("BMP280 initialise");
                    bmp = Some(sensor);
                }
                Err(err) => log_bmp_error!("init", err),
            }
        }

        oled.clear();
        oled.draw_rect(0, 0, 128, 64, true);
        oled.draw_text(8, 1, "Hazard3 ESP32-C3");

        let mut drop_sensor = false;
        if let Some(sensor) = bmp.as_mut() {
            match sensor.read().await {
                Ok(data) => {
                    let cdeg = data.temperature_cdeg;
                    let sign = if cdeg < 0 { "-" } else { "" };
                    let abs = cdeg.abs();
                    let press_pa = data.pressure_pa256 / 256;

                    println!(
                        "Temp: {}{}.{:02} C | Press: {} Pa",
                        sign,
                        abs / 100,
                        abs % 100,
                        press_pa
                    );

                    let mut t_line = LineBuf::<24>::new();
                    let _ = write!(t_line, "T: {}{}.{:02} C", sign, abs / 100, abs % 100);
                    oled.draw_text(8, 3, t_line.as_str());

                    let mut p_line = LineBuf::<24>::new();
                    let _ = write!(p_line, "P: {} Pa", press_pa);
                    oled.draw_text(8, 5, p_line.as_str());
                }
                Err(err) => {
                    log_bmp_error!("lecture", err);
                    oled.draw_text(8, 3, "BMP280 err I2C");
                    oled.draw_text(8, 5, "Retry...");
                    drop_sensor = true;
                }
            }
        } else {
            oled.draw_text(8, 3, "BMP280 absent");
            oled.draw_text(8, 5, "Verifier 0x76/0x77");
        }
        if drop_sensor {
            // Re-initialise the sensor on the next iteration.
            bmp = None;
        }

        if oled_ready && oled.flush().await.is_err() {
            println!("SSD1306 flush NACK, re-init au prochain tour");
            oled_ready = false;
        }
        Timer::after(Duration::from_secs(1)).await;
    }
}
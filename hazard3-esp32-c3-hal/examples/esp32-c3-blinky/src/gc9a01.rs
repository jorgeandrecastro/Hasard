#![no_std]
#![no_main]

use core::convert::Infallible;

use embedded_hal::digital::OutputPin;
use esp_backtrace as _;
use hazard3_embedded_hal::shared_bus::asynch::spi::SpiDevice;
use hazard3_esp32_c3_hal as hal;
use hazard3_gc9a01::{Color, Gc9a01};
use hazard3_sync::{blocking_mutex::raw::NoopRawMutex, mutex::Mutex};

esp_bootloader_esp_idf::esp_app_desc!();

struct Output<const N: u8> {
    pin: hal::gpio::Pin<N>,
}

impl<const N: u8> Output<N> {
    fn new() -> Self {
        let mut pin = hal::gpio::Pin::<N>::new();
        pin.set_as_output();
        pin.set_high();
        Self { pin }
    }
}

impl<const N: u8> embedded_hal::digital::ErrorType for Output<N> {
    type Error = Infallible;
}

impl<const N: u8> OutputPin for Output<N> {
    fn set_low(&mut self) -> Result<(), Self::Error> {
        self.pin.set_low();
        Ok(())
    }

    fn set_high(&mut self) -> Result<(), Self::Error> {
        self.pin.set_high();
        Ok(())
    }
}

#[hazard3_executor::main(entry = "esp_riscv_rt::entry")]
async fn main(_spawner: hazard3_executor::Spawner) {
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    hal::time_driver::init();

    let spi = hal::spi::Spi2::new(
        2,
        3,
        7,
        hal::spi::Config::new()
            .frequency(10_000_000)
            .mode(hal::spi::Mode::Mode0),
    )
    .expect("SPI configuration");

    let spi_bus = Mutex::<NoopRawMutex, _>::new(spi);
    let spi_device = SpiDevice::new(&spi_bus, Output::<8>::new());
    let dc = Output::<9>::new();
    let rst = Output::<10>::new();
    let mut display = Gc9a01::new(spi_device, dc, rst);

    display.init().await.expect("GC9A01 init");
    display.fill_screen(Color::BLACK).await.expect("clear");
    display
        .fill_rect(40, 40, 160, 160, Color::BLUE)
        .await
        .expect("fill rect");
    display
        .draw_str(48, 112, b"HAZARD3", Color::WHITE, Color::BLUE)
        .await
        .expect("draw text");

    loop {}
}

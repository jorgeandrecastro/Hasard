#![no_std]
#![no_main]

use core::convert::Infallible;

use embedded_hal::digital::OutputPin;
use esp_backtrace as _;
use esp_println::println;
use hasard_embedded_hal::shared_bus::asynch::spi::SpiDevice;
use hasard_esp32_c3_hal as hal;
use hasard_gc9a01::{Color, Gc9a01};
use hasard_sync::{blocking_mutex::raw::NoopRawMutex, mutex::Mutex};

esp_bootloader_esp_idf::esp_app_desc!();

struct Output<const N: u8> {
    pin: hal::gpio::Pin<N>,
}

impl<const N: u8> Output<N> {
    /// Sortie initialisée à l'état haut (CS inactif, RST relâché, DC/BLK à 1).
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

/// Affiche l'erreur puis s'arrête proprement au lieu de paniquer.
macro_rules! check {
    ($label:expr, $e:expr) => {
        match $e {
            Ok(v) => {
                println!("OK  : {}", $label);
                v
            }
            Err(e) => {
                println!("ERR : {} -> {:?}", $label, e);
                loop {
                    hasard_time::Timer::after_millis(1_000).await;
                }
            }
        }
    };
}

#[hasard_executor::main(entry = "esp_riscv_rt::entry")]
async fn main(_spawner: hasard_executor::Spawner) {
    println!("1. Entree dans main");

    // Attention : esp_hal::init peut changer l'horloge CPU/APB (160 MHz par defaut).
    // Ton pilote SPI doit calculer son diviseur a partir de l'horloge reelle.
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    hal::time_driver::init();
    println!("2. HAL et time_driver initialises");

    let mut blink_pin = Output::<4>::new();

    // Retroeclairage : a activer si BLK n'est PAS reliee au 3V3.
    // let _blk = Output::<5>::new(); // adapte le numero de GPIO

    println!("3. Configuration SPI2");
    let spi = hal::spi::Spi2::new(
        2,
        3,
        7,
        hal::spi::Config::new()
            // Commence lentement pour valider le pilote, puis monte a 10-40 MHz.
            .frequency(1_000_000)
            .mode(hal::spi::Mode::Mode0),
    )
    .expect("SPI configuration");
    println!("4. SPI2 OK");

    let spi_bus = Mutex::<NoopRawMutex, _>::new(spi);
    let spi_device = SpiDevice::new(&spi_bus, Output::<8>::new()); // CS
    let dc = Output::<9>::new();
    let rst = Output::<10>::new();

    let mut display = Gc9a01::new(spi_device, dc, rst);

    println!("5. Avant display.init()");
    check!("display.init()", display.init().await);

    // Test des couleurs : chaque couleur doit remplir tout l'ecran.
    check!("fill RED", display.fill_screen(Color::RED).await);
    hasard_time::Timer::after_millis(800).await;
    check!("fill GREEN", display.fill_screen(Color::GREEN).await);
    hasard_time::Timer::after_millis(800).await;
    check!("fill BLUE", display.fill_screen(Color::BLUE).await);
    hasard_time::Timer::after_millis(800).await;

    check!("clear", display.fill_screen(Color::BLACK).await);
    check!("fill_rect", display.fill_rect(40, 40, 160, 160, Color::BLUE).await);
    let label = b"HASARD";
    let text_w = (label.len() as u16) * 6 - 1;
    let x = (240u16 - text_w) / 2;
    check!(
        "draw_str",
        display.draw_str(x, 116, label, Color::WHITE, Color::BLUE).await
    );
    println!("8. Dessin termine, entree boucle blinky");

    let mut state = false;
    loop {
        state = !state;
        if state {
            let _ = blink_pin.set_high();
        } else {
            let _ = blink_pin.set_low();
        }
        println!("Tick blinky: {}", state);
        hasard_time::Timer::after_millis(1_000).await;
    }
}

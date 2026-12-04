//! Interrupt binding for peripheral drivers.
//!
//! Peripherals call [`bind`] instead of reaching into `esp_hal::interrupt`
//! themselves, so the dependency on `esp-hal` stays in this one place.
//!
//! Only `bind_handler`, `InterruptHandler` and `Priority` are used from
//! `esp-hal`, exactly as the I2C driver did before. As before, `bind` leaves
//! the *peripheral-level* interrupt sources masked: the driver arms them when
//! it needs them.
//!
//! Gate this module with the same feature as its users
//! (`#[cfg(feature = "i2c-irq")] pub mod interrupt;` in `lib.rs`).

use esp_hal::interrupt::{InterruptHandler, Priority as EspPriority, bind_handler};

pub use esp_hal::peripherals::Interrupt;

/// CPU interrupt priority, `P1` (lowest) to `P15` (highest).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Priority {
    P1,
    P2,
    P3,
    P4,
    P5,
    P6,
    P7,
    P8,
    P9,
    P10,
    P11,
    P12,
    P13,
    P14,
    P15,
}

impl Priority {
    const fn to_esp(self) -> EspPriority {
        match self {
            Priority::P1 => EspPriority::Priority1,
            Priority::P2 => EspPriority::Priority2,
            Priority::P3 => EspPriority::Priority3,
            Priority::P4 => EspPriority::Priority4,
            Priority::P5 => EspPriority::Priority5,
            Priority::P6 => EspPriority::Priority6,
            Priority::P7 => EspPriority::Priority7,
            Priority::P8 => EspPriority::Priority8,
            Priority::P9 => EspPriority::Priority9,
            Priority::P10 => EspPriority::Priority10,
            Priority::P11 => EspPriority::Priority11,
            Priority::P12 => EspPriority::Priority12,
            Priority::P13 => EspPriority::Priority13,
            Priority::P14 => EspPriority::Priority14,
            Priority::P15 => EspPriority::Priority15,
        }
    }
}

/// Binds `handler` to `interrupt` at the given priority.
pub fn bind(interrupt: Interrupt, handler: extern "C" fn(), priority: Priority) {
    bind_handler(interrupt, InterruptHandler::new(handler, priority.to_esp()));
}

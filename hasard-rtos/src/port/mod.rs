//! Port layer (arch/chip-specific).
//!
//! `bl616` is the only implemented port today (T-Head E907, RV32IMAFC, CLIC).
//! Future ports (gd32vw55x N307/ECLIC, esp32c3 RV32IMC/CLINT...) should expose
//! the same scheduler-facing interface.

#[cfg(any(
    all(feature = "bl616", feature = "esp32c3"),
    all(feature = "bl616", feature = "gd32vw55x"),
    all(feature = "bl616", feature = "rp2350"),
    all(feature = "esp32c3", feature = "gd32vw55x"),
    all(feature = "esp32c3", feature = "rp2350"),
    all(feature = "gd32vw55x", feature = "rp2350"),
))]
compile_error!("Select exactly one hasard-rtos port feature");

#[cfg(feature = "bl616")]
mod bl61x;
#[cfg(feature = "bl616")]
pub use bl61x::*;

#[cfg(feature = "esp32c3")]
mod esp32c3;
#[cfg(feature = "esp32c3")]
pub use esp32c3::*;

#[cfg(feature = "gd32vw55x")]
mod gd32vw55x;
#[cfg(feature = "gd32vw55x")]
pub use gd32vw55x::*;


#[cfg(feature = "rp2350")]
mod rp2350;
#[cfg(feature = "rp2350")]
pub use rp2350::*;

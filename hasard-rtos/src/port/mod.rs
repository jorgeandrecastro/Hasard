//! Port layer (arch/chip-specific).
//!
//! `bl616` is the only implemented port today (T-Head E907, RV32IMAFC, CLIC).
//! Future ports (gd32vw55x N307/ECLIC, esp32c3 RV32IMC/CLINT...) should expose
//! the same scheduler-facing interface.

#[cfg(all(feature = "bl616", feature = "esp32c3"))]
compile_error!("Select exactly one hazard-rtos port feature");

#[cfg(feature = "bl616")]
mod bl61x;
#[cfg(feature = "bl616")]
pub use bl61x::*;

#[cfg(feature = "esp32c3")]
mod esp32c3;
#[cfg(feature = "esp32c3")]
pub use esp32c3::*;

//! Interrupt support for ESP32-C3.

pub use crate::pac::Interrupt;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Priority {
    P0,
    P1,
    P2,
    P3,
}

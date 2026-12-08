//! Bus timing computation for the ESP32-C3 I2C controller.
//!
//! This module is **pure**: it does not touch any register and does not
//! depend on the rest of the crate, so it can be tested on the host without
//! building the HAL:
//!
//! ```text
//! rustc --test --edition 2021 src/i2c/timing.rs -o /tmp/timing_tests && /tmp/timing_tests
//! ```

/// Source clock of the controller (XTAL).
pub(crate) const SCLK_HZ: u32 = 40_000_000;
/// Lowest supported SCL frequency.
pub(crate) const MIN_FREQ: u32 = 1_000;
/// Highest supported SCL frequency (fast mode).
pub(crate) const MAX_FREQ: u32 = 400_000;

/// Bus timing parameters for a given frequency.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) struct Timing {
    /// Source clock divider (1-based).
    pub(crate) div: u32,
    /// SCL low period, in divided-clock cycles.
    pub(crate) scl_low: u32,
    /// SCL high period (excluding `scl_wait_high`).
    pub(crate) scl_high: u32,
    /// Extra wait after SCL is released, for clock stretching.
    pub(crate) scl_wait_high: u32,
    /// SDA hold time after the SCL falling edge.
    pub(crate) sda_hold: u32,
    /// SDA sampling point.
    pub(crate) sda_sample: u32,
    /// START / STOP setup time.
    pub(crate) setup: u32,
    /// START / STOP hold time.
    pub(crate) hold: u32,
}

impl Timing {
    /// Same computation as the ESP-IDF driver for the C3 controller.
    ///
    /// `freq` must be within [`MIN_FREQ`]..=[`MAX_FREQ`]; the caller validates it.
    pub(crate) fn compute(freq: u32) -> Self {
        debug_assert!((MIN_FREQ..=MAX_FREQ).contains(&freq));
        let div = SCLK_HZ / (freq * 1024) + 1;
        let sclk = SCLK_HZ / div;
        let half = sclk / freq / 2;
        let scl_wait_high = if freq >= 80_000 { half / 2 - 2 } else { half / 4 };
        Self {
            div,
            scl_low: half,
            scl_high: half - scl_wait_high,
            scl_wait_high,
            sda_hold: half / 2,
            sda_sample: half / 2 - 1,
            setup: half,
            hold: half,
        }
    }
}


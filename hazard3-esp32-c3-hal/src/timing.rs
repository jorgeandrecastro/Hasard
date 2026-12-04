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

#[cfg(test)]
mod tests {
    use super::*;

    /// Does `v` fit in a register field of `bits` bits?
    fn fits(v: u32, bits: u32) -> bool {
        v < (1 << bits)
    }

    /// Frequency actually produced by these timings (one period = low + high + wait).
    fn actual_freq(t: &Timing) -> f64 {
        let sclk = (SCLK_HZ / t.div) as f64;
        sclk / (t.scl_low + t.scl_high + t.scl_wait_high) as f64
    }

    #[test]
    fn standard_mode_100khz() {
        let t = Timing::compute(100_000);
        assert_eq!(t.div, 1);
        assert_eq!(t.scl_low, 200);
        assert_eq!(t.scl_wait_high, 98);
        assert_eq!(t.scl_high, 102);
        assert_eq!(t.sda_hold, 100);
        assert_eq!(t.sda_sample, 99);
        assert_eq!(t.setup, 200);
        assert_eq!(t.hold, 200);
        assert_eq!(actual_freq(&t), 100_000.0);
    }

    #[test]
    fn fast_mode_400khz() {
        let t = Timing::compute(400_000);
        assert_eq!(t.div, 1);
        assert_eq!(t.scl_low, 50);
        assert_eq!(t.scl_wait_high, 23);
        assert_eq!(t.scl_high, 27);
        assert_eq!(t.sda_hold, 25);
        assert_eq!(t.sda_sample, 24);
        assert_eq!(actual_freq(&t), 400_000.0);
    }

    #[test]
    fn slowest_1khz() {
        let t = Timing::compute(1_000);
        assert_eq!(t.div, 40);
        assert_eq!(t.scl_low, 500);
        assert_eq!(t.scl_wait_high, 125);
        assert_eq!(t.scl_high, 375);
    }

    /// Every supported frequency: no underflow, every value fits its register
    /// field, and the resulting SCL frequency is within 2 % of the request.
    #[test]
    fn sweep_all_frequencies() {
        for f in MIN_FREQ..=MAX_FREQ {
            let t = Timing::compute(f);
            assert!(t.div >= 1 && fits(t.div - 1, 8), "div @ {f}");
            assert!(t.scl_low >= 1 && fits(t.scl_low - 1, 9), "scl_low @ {f}");
            assert!(t.scl_high >= 1 && fits(t.scl_high, 9), "scl_high @ {f}");
            assert!(fits(t.scl_wait_high, 7), "scl_wait_high @ {f}");
            assert!(fits(t.sda_hold, 9), "sda_hold @ {f}");
            assert!(fits(t.sda_sample, 9), "sda_sample @ {f}");
            assert!(t.hold >= 1 && fits(t.hold - 1, 9), "hold @ {f}");
            assert!(fits(t.setup, 9), "setup @ {f}");
            let err = (actual_freq(&t) - f as f64).abs() / f as f64;
            assert!(err < 0.02, "freq error {err} @ {f}");
        }
    }
}

//! Pure USART baud-rate computation (no register access, testable on a PC).
//!
//! CH32V203 USART, oversampling by 16: `baud = pclk / USARTDIV`, where
//! `USARTDIV = mantissa + fraction / 16`. BRR holds `mantissa << 4 | fraction`,
//! so it is simply `round(pclk / baud)`. Rounding to the nearest sixteenth
//! carries into the mantissa on its own: there is no "fraction == 16" case.
//!
//! Host tests: `rustc --edition 2024 --test src/uart_baud.rs -o /tmp/baud && /tmp/baud`

/// Largest mantissa (12 bits).
const MAX_MANTISSA: u64 = 0xFFF;
/// Largest accepted deviation, in permille (1 %). The receiver on the other
/// side has its own error, which adds to ours.
const MAX_ERROR_PERMILLE: u64 = 10;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Divider {
    pub mantissa: u16,
    /// In sixteenths, 0..=15.
    pub fraction: u8,
}

impl Divider {
    /// Value of the whole divider in sixteenths (the BRR content).
    pub const fn div16(self) -> u32 {
        ((self.mantissa as u32) << 4) | self.fraction as u32
    }

    /// Baud rate actually produced, rounded to the nearest integer.
    pub const fn actual_baud(self, pclk_hz: u32) -> u32 {
        let d = self.div16() as u64;
        if d == 0 {
            return 0;
        }
        ((pclk_hz as u64 + d / 2) / d) as u32
    }
}

/// Returns the divider for `baud`, or `None` if it cannot be produced within
/// 1 % (or at all: mantissa 0 or beyond 12 bits).
pub const fn divider(pclk_hz: u32, baud: u32) -> Option<Divider> {
    if baud == 0 || pclk_hz == 0 {
        return None;
    }
    let pclk = pclk_hz as u64;
    let baud64 = baud as u64;

    let div16 = (pclk + baud64 / 2) / baud64;
    let mantissa = div16 >> 4;
    if mantissa == 0 || mantissa > MAX_MANTISSA {
        return None;
    }
    let result = Divider {
        mantissa: mantissa as u16,
        fraction: (div16 & 0xF) as u8,
    };
    let error = (result.actual_baud(pclk_hz) as u64).abs_diff(baud64);
    if error * 1000 > baud64 * MAX_ERROR_PERMILLE {
        return None;
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_rates() {
        // 8 MHz / 115200 = 69.4 -> 69 = 4 + 5/16
        let d = divider(8_000_000, 115_200).unwrap();
        assert_eq!((d.mantissa, d.fraction), (4, 5));
        // 72 MHz / 115200 = 625 exactly = 39 + 1/16
        let d = divider(72_000_000, 115_200).unwrap();
        assert_eq!((d.mantissa, d.fraction), (39, 1));
        assert_eq!(d.actual_baud(72_000_000), 115_200);
        // 8 MHz / 9600 = 833.3 -> 833 = 52 + 1/16
        let d = divider(8_000_000, 9_600).unwrap();
        assert_eq!((d.mantissa, d.fraction), (52, 1));
    }

    #[test]
    fn maximum_is_pclk_over_16() {
        let d = divider(8_000_000, 500_000).unwrap();
        assert_eq!((d.mantissa, d.fraction), (1, 0));
        assert_eq!(divider(8_000_000, 600_000), None);
        assert_eq!(divider(8_000_000, 1_000_000), None);
    }

    #[test]
    fn minimum_is_limited_by_12_bit_mantissa() {
        assert_eq!(divider(8_000_000, 100), None);
        assert_eq!(divider(8_000_000, 122), None); // 65573 / 16 = 4098 > 0xFFF
        assert!(divider(8_000_000, 123).is_some()); // 65040 / 16 = 4065
    }

    #[test]
    fn rejects_zero() {
        assert_eq!(divider(0, 115_200), None);
        assert_eq!(divider(8_000_000, 0), None);
    }

    #[test]
    fn rejects_inaccurate_rates() {
        // 8 MHz / 460800 = 17.36 -> 17 -> 470588 baud, +2.1 %
        assert_eq!(divider(8_000_000, 460_800), None);
    }

    #[test]
    fn rounding_carries_into_mantissa() {
        // 255.97 sixteenths must become mantissa 16, fraction 0, never 15 + 16/16.
        let d = divider(25_597, 100).unwrap();
        assert_eq!((d.mantissa, d.fraction), (16, 0));
    }

    #[test]
    fn error_is_always_within_limit() {
        for pclk in [8_000_000u32, 48_000_000, 72_000_000, 144_000_000] {
            for baud in [
                1_200u32, 9_600, 19_200, 57_600, 115_200, 230_400, 460_800, 921_600, 2_000_000,
            ] {
                if let Some(d) = divider(pclk, baud) {
                    let err = (d.actual_baud(pclk) as u64).abs_diff(baud as u64);
                    assert!(err * 1000 <= baud as u64 * 10, "{pclk} {baud}");
                    assert!(d.fraction < 16 && d.mantissa >= 1);
                }
            }
        }
    }
}

//! Pure UART baud-rate computation (no register access, testable on a PC).
//!
//! `baud = sclk / (sclk_div * (integer + fraction / 16))`
//!
//! Host tests: `rustc --edition 2024 --test src/uart_baud.rs -o /tmp/baud && /tmp/baud`

/// XTAL clock of the ESP32-C3. Independent of the CPU and APB frequencies.
pub const XTAL_HZ: u32 = 40_000_000;

/// Highest baud rate accepted by this driver.
pub const MAX_BAUD: u32 = 5_000_000;

const MAX_INTEGER: u64 = 0xFFF; // CLKDIV.CLKDIV, 12 bits
const MAX_SCLK_DIV: u64 = 256; // CLK_CONF.SCLK_DIV_NUM, 8 bits, stores n - 1
const MAX_ERROR_PERMILLE: u64 = 20;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Divider {
    /// Value for `CLK_CONF.SCLK_DIV_NUM` (prescaler minus one).
    pub sclk_div_num: u8,
    /// Value for `CLKDIV.CLKDIV`.
    pub integer: u16,
    /// Value for `CLKDIV.FRAG`, in sixteenths.
    pub fraction: u8,
}

impl Divider {
    /// Baud rate actually produced, rounded to the nearest integer.
    pub const fn actual_baud(self, sclk_hz: u32) -> u32 {
        let div16 = self.integer as u64 * 16 + self.fraction as u64;
        let den = (self.sclk_div_num as u64 + 1) * div16;
        ((sclk_hz as u64 * 16 + den / 2) / den) as u32
    }
}

/// Returns the dividers for `baud`, or `None` if it cannot be produced
/// within 2 %.
pub const fn divider(sclk_hz: u32, baud: u32) -> Option<Divider> {
    if baud == 0 || baud > MAX_BAUD {
        return None;
    }
    let sclk = sclk_hz as u64;
    let baud64 = baud as u64;

    let sclk_div = sclk.div_ceil(MAX_INTEGER * baud64);
    if sclk_div == 0 || sclk_div > MAX_SCLK_DIV {
        return None;
    }
    let den = baud64 * sclk_div;
    let div16 = (sclk * 16 + den / 2) / den;
    let integer = div16 / 16;
    if integer == 0 || integer > MAX_INTEGER {
        return None;
    }
    let result = Divider {
        sclk_div_num: (sclk_div - 1) as u8,
        integer: integer as u16,
        fraction: (div16 % 16) as u8,
    };
    let error = (result.actual_baud(sclk_hz) as u64).abs_diff(baud64);
    if error * 1000 > baud64 * MAX_ERROR_PERMILLE {
        return None;
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_rates_are_within_half_a_percent() {
        for baud in [
            300, 1_200, 2_400, 4_800, 9_600, 19_200, 38_400, 57_600, 115_200, 230_400, 460_800, 921_600, 1_000_000,
            2_000_000, 5_000_000,
        ] {
            let d = divider(XTAL_HZ, baud).unwrap();
            let error = d.actual_baud(XTAL_HZ).abs_diff(baud);
            assert!(error as u64 * 1000 <= baud as u64 * 5, "{baud}: {d:?}");
        }
    }

    #[test]
    fn known_value_115200() {
        let d = divider(XTAL_HZ, 115_200).unwrap();
        assert_eq!((d.sclk_div_num, d.integer, d.fraction), (0, 347, 4));
    }

    #[test]
    fn low_rate_uses_the_prescaler() {
        assert!(divider(XTAL_HZ, 300).unwrap().sclk_div_num > 0);
    }

    #[test]
    fn rejects_impossible_rates() {
        assert_eq!(divider(XTAL_HZ, 0), None);
        assert_eq!(divider(XTAL_HZ, MAX_BAUD + 1), None);
        assert_eq!(divider(XTAL_HZ, 1), None);
        assert_eq!(divider(0, 9_600), None);
    }

    #[test]
    fn every_rate_from_300_to_max_is_accurate() {
        for baud in 300..=MAX_BAUD {
            assert!(divider(XTAL_HZ, baud).is_some(), "{baud}");
        }
    }
}

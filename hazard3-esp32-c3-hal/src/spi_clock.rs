/// ESP32-C3 GP-SPI2 clock source.
///
/// The first implementation assumes the standard 80 MHz GP-SPI2 source.
/// This must be revisited if the HAL gains configurable clock-tree support.
pub(crate) const SOURCE_HZ: u32 = 80_000_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Divider {
    pub register: u32,
    pub actual_hz: u32,
}

pub(crate) fn calculate(source_hz: u32, target_hz: u32) -> Option<Divider> {
    if source_hz == 0 || target_hz == 0 || target_hz > source_hz {
        return None;
    }

    if target_hz == source_hz {
        return Some(Divider {
            register: 1 << 31,
            actual_hz: source_hz,
        });
    }

    let required = source_hz.div_ceil(target_hz);

    let mut best: Option<(u32, u32, u32)> = None;

    // Hardware fields:
    // SPI_CLKDIV_PRE: 4 bits, divider = field + 1
    // SPI_CLKCNT_N:   6 bits, divider = field + 1
    for pre_div in 1u32..=16 {
        for n_div in 1u32..=64 {
            let total = pre_div * n_div;

            if total < required {
                continue;
            }

            match best {
                Some((best_total, _, _)) if total >= best_total => {}
                _ => best = Some((total, pre_div, n_div)),
            }
        }
    }

    let (total, pre_div, n_div) = best?;

    let pre = pre_div - 1;
    let n = n_div - 1;
    let high = (n_div / 2).saturating_sub(1);

    let register = (pre << 18) | (n << 12) | (high << 6) | n;

    Some(Divider {
        register,
        actual_hz: source_hz / total,
    })
}

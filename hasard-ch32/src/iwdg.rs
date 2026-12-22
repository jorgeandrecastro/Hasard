//! Independent watchdog (IWDG) for CH32V203.
//!
//! Clocked by LSI (~128 kHz). Once started it cannot be stopped (except reset).

use crate::pac;
use crate::rcc;

const KEY_RELOAD: u16 = 0xAAAA;
const KEY_ENABLE: u16 = 0xCCCC;
const KEY_UNLOCK: u16 = 0x5555;

/// Prescaler divider for the IWDG counter clock (LSI / divider).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Prescaler {
    Div4 = 0,
    Div8 = 1,
    Div16 = 2,
    Div32 = 3,
    Div64 = 4,
    Div128 = 5,
    Div256 = 6,
}

impl Prescaler {
    pub const fn divider(self) -> u16 {
        match self {
            Self::Div4 => 4,
            Self::Div8 => 8,
            Self::Div16 => 16,
            Self::Div32 => 32,
            Self::Div64 => 64,
            Self::Div128 => 128,
            Self::Div256 => 256,
        }
    }
}

/// Independent watchdog handle.
pub struct Iwdg {
    regs: pac::iwdg::Iwdg,
}

impl Iwdg {
    /// Enable LSI, configure prescaler/reload, start the watchdog.
    ///
    /// `reload` is 0..=0x0FFF. Timeout ≈ `(reload + 1) * divider / 128_000` seconds.
    /// Example: prescaler Div64, reload 1999 => ~1 s.
    pub fn new(prescaler: Prescaler, reload: u16) -> Self {
        assert!(reload <= 0x0FFF);
        rcc::enable_lsi();
        let regs = pac::IWDG;
        regs.ctlr().write(|w| w.set_key(KEY_UNLOCK));
        regs.pscr().write(|w| w.set_pr(prescaler as u8));
        regs.rldr().write(|w| w.set_rl(reload));
        while regs.statr().read().pvu() || regs.statr().read().rvu() {}
        regs.ctlr().write(|w| w.set_key(KEY_RELOAD)); // load values
        regs.ctlr().write(|w| w.set_key(KEY_ENABLE));
        Self { regs }
    }

    /// Reload ("pet") the watchdog to prevent reset.
    pub fn pet(&self) {
        self.regs.ctlr().write(|w| w.set_key(KEY_RELOAD));
    }

    /// Compute reload value for a timeout in milliseconds (LSI ≈ 128 kHz).
    /// Picks the smallest prescaler that fits. Returns (prescaler, reload).
    pub fn reload_for_ms(ms: u32) -> (Prescaler, u16) {
        const LSI_HZ: u32 = 128_000;
        let ticks = (ms as u64 * LSI_HZ as u64 / 1000) as u32;
        for pr in [Prescaler::Div4, Prescaler::Div8, Prescaler::Div16, Prescaler::Div32, Prescaler::Div64, Prescaler::Div128, Prescaler::Div256] {
            let div = pr.divider() as u32;
            let reload = ticks / div;
            if reload > 0 && reload <= 0x1000 {
                return (pr, (reload - 1) as u16);
            }
        }
        (Prescaler::Div256, 0x0FFF)
    }

    /// Start with a timeout in milliseconds (approximate, LSI RC).
    pub fn new_ms(ms: u32) -> Self {
        let (pr, rl) = Self::reload_for_ms(ms);
        Self::new(pr, rl)
    }
}

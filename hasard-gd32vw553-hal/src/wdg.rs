//! Free watchdog timer (FWDGT) driver.
//!
//! The FWDGT runs from the independent IRC32K oscillator (~32 kHz).
//! Once enabled it cannot be stopped; the system resets when the
//! reload counter expires without a [`Fwdgt::feed`]. Timeout is
//! `(prescaler * (reload + 1)) / 32000` seconds.

use crate::pac;

/// FWDGT prescaler (divider of the IRC32K clock).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Prescaler {
    /// Divide by 4.
    Div4,
    /// Divide by 8.
    Div8,
    /// Divide by 16.
    Div16,
    /// Divide by 32.
    Div32,
    /// Divide by 64.
    Div64,
    /// Divide by 128.
    Div128,
    /// Divide by 256.
    Div256,
}

impl Prescaler {
    fn code(self) -> u8 {
        match self {
            Prescaler::Div4 => 0,
            Prescaler::Div8 => 1,
            Prescaler::Div16 => 2,
            Prescaler::Div32 => 3,
            Prescaler::Div64 => 4,
            Prescaler::Div128 => 5,
            Prescaler::Div256 => 6,
        }
    }

    /// The divider value.
    pub fn divider(self) -> u32 {
        4 << u32::from(self.code())
    }
}

/// FWDGT configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Config {
    /// IRC32K prescaler.
    pub prescaler: Prescaler,
    /// Reload value (0..=0xFFF): the counter counts down from here.
    pub reload: u16,
}

impl Default for Config {
    /// ~8.2 s timeout (prescaler 64, reload 0xFFF).
    fn default() -> Self {
        Self {
            prescaler: Prescaler::Div64,
            reload: 0xFFF,
        }
    }
}

/// Free watchdog timer. Once started it runs until reset.
pub struct Fwdgt {
    regs: pac::Fwdgt,
}

const CTL_ACCESS_ENABLE: u16 = 0x5555;
const CTL_RELOAD: u16 = 0xAAAA;
const CTL_ENABLE: u16 = 0xCCCC;

impl Fwdgt {
    /// Configures and starts the watchdog.
    ///
    /// The timeout is approximately
    /// `prescaler.divider() * (reload + 1) / 32_000` seconds (IRC32K
    /// frequency varies with voltage/temperature; this is a safety
    /// net, not a precision timer).
    pub fn new(regs: pac::Fwdgt, config: Config) -> Self {
        // The FWDGT counts on IRC32K, which may be off at reset: enable
        // it (RSTSCK.IRC32KEN) and wait for stabilization. Without this
        // the prescaler/reload update flags never clear and the polls
        // below hang forever.
        // SAFETY: fixed-layout RCU register block at RCU_BASE.
        let rcu = unsafe { &*(pac::memory_map::RCU_BASE as *const pac::rcu::RegisterBlock) };
        rcu.rstsck().modify(|_r, w| w.irc32ken().set_bit());
        for _ in 0..500_000 {
            if rcu.rstsck().read().irc32kstb().bit_is_set() {
                break;
            }
        }

        let wdg = Self { regs };
        wdg.regs.ctl().write(|w| unsafe { w.cmd().bits(CTL_ACCESS_ENABLE) });
        wdg.regs
            .psc()
            .write(|w| unsafe { w.psc().bits(config.prescaler.code()) });
        // Bounded polls, like the SPL (which reports a timeout error
        // and carries on): proceed even if a flag never clears.
        for _ in 0..1_000_000 {
            if wdg.regs.stat().read().pud().bit_is_clear() {
                break;
            }
        }
        wdg.regs.rld().write(|w| unsafe { w.rld().bits(config.reload & 0xFFF) });
        for _ in 0..1_000_000 {
            if wdg.regs.stat().read().rud().bit_is_clear() {
                break;
            }
        }
        wdg.regs.ctl().write(|w| unsafe { w.cmd().bits(CTL_ENABLE) });
        wdg
    }

    /// Reloads the counter (must be called before it expires).
    pub fn feed(&mut self) {
        self.regs.ctl().write(|w| unsafe { w.cmd().bits(CTL_RELOAD) });
    }
}

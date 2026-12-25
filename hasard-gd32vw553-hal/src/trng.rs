//! True random number generator (TRNG) driver.
//!
//! The GD32VW553 TRNG (`TRNG_BASE 0x4C06_0800`) produces 32-bit random
//! words. The TRNG kernel clock is `PLLDIG / (TRNGCKDIV + 1)` (see
//! `RCU_ADDCTL.TRNGCKDIV`). PLLDIG must be configured and locked before
//! reading; [`Trng::enable_plldig_irc16m`] provides a minimal bring-up
//! (IRC16M source, does not switch the system clock).

use crate::pac;

/// TRNG driver error.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Error {
    /// Clock or seed error reported by the TRNG (CECS/SECS).
    Entropy,
    /// Data not ready before timeout (usually TRNG kernel clock missing).
    Timeout,
}

/// TRNG peripheral handle.
pub struct Trng {
    regs: pac::Trng,
}

impl Trng {
    /// Enable PLLDIG from IRC16M for TRNG use only (no system-clock switch).
    ///
    /// Mirrors SDK PLLDIG setup (IRC16M * 60 = 960MHz VCO, /2 = 480MHz output)
    /// but leaves `RCU_CFG0.SCS` unchanged. Call before [`Self::new`] when the
    /// system runs from IRC16M and PLLDIG is off. Returns `true` when PLLDIG is
    /// locked.
    pub fn enable_plldig_irc16m() -> bool {
        unsafe {
            let rcu = &*pac::Rcu::ptr();
            rcu.ctl().modify(|_, w| w.irc16men().set_bit().irc16mrfon().set_bit());
            let mut spins = 0u32;
            while rcu.ctl().read().irc16mstb().bit_is_clear() {
                spins += 1;
                if spins > 2_000_000 { return false; }
            }

            // PLLDIG source = IRC16M (bit clear).
            rcu.pll().modify(|_, w| w.plldigsel().clear_bit());
            // VCO = 16MHz * 60 = 960MHz.
            rcu.plldigcfg1().write(|w| w.bits(((960u32 << 21) / 16) & 0x7FFF_FFFF));
            // 480MHz output (SDK: RCU_PLLDIG_480M == 3), sys divider left as-is.
            rcu.plldigcfg0().modify(|_, w| w.plldigosel().bits(3));

            rcu.cfg1().modify(|_, w| w.bgpu().set_bit());
            rcu.ctl().modify(|_, w| w.plldigpu().set_bit().plldigen().set_bit());
            spins = 0;
            while rcu.ctl().read().plldigstb().bit_is_clear() {
                spins += 1;
                if spins > 4_000_000 { return false; }
            }
            true
        }
    }

    /// Returns true when PLLDIG is locked/stable.
    pub fn plldig_ready() -> bool {
        unsafe { (*pac::Rcu::ptr()).ctl().read().plldigstb().bit_is_set() }
    }

    /// Enable the TRNG bus clock/reset and the peripheral.
    ///
    /// This does not configure PLLDIG or TRNGCKDIV; set them first (see
    /// [`Self::enable_plldig_irc16m`] and [`Self::set_clock_divider`]).
    pub fn new(regs: pac::Trng) -> Self {
        unsafe {
            let rcu = &*pac::Rcu::ptr();
            rcu.ahb2en().modify(|_, w| w.trngen().set_bit());
            rcu.ahb2rst().modify(|_, w| w.trngrst().set_bit());
            rcu.ahb2rst().modify(|_, w| w.trngrst().clear_bit());
        }
        regs.stat().write(|w| unsafe { w.bits(0) });
        regs.ctl().write(|w| w.trngen().set_bit().ie().clear_bit());
        Self { regs }
    }

    /// Set TRNG clock divider: TRNGCLK = PLLDIG / (div + 1), div in 0..=31.
    pub fn set_clock_divider(div: u8) {
        unsafe {
            (*pac::Rcu::ptr())
                .addctl()
                .modify(|_, w| w.trngckdiv().bits(div & 0x1f));
        }
    }

    /// Read raw STATUS register.
    pub fn status(&self) -> u32 {
        self.regs.stat().read().bits()
    }

    /// Read raw CTL register.
    pub fn ctl(&self) -> u32 {
        self.regs.ctl().read().bits()
    }

    /// Read one 32-bit random value (blocking, polls DRDY with timeout).
    pub fn random_u32(&mut self) -> Result<u32, Error> {
        let mut spins: u32 = 0;
        loop {
            let stat = self.regs.stat().read();
            if stat.cecs().bit_is_set() || stat.secs().bit_is_set() {
                self.regs
                    .stat()
                    .modify(|_, w| w.ceif().clear_bit().seif().clear_bit());
                self.regs.ctl().modify(|_, w| w.trngen().clear_bit());
                self.regs.ctl().modify(|_, w| w.trngen().set_bit());
                return Err(Error::Entropy);
            }
            if stat.drdy().bit_is_set() {
                return Ok(self.regs.data().read().trndata().bits());
            }
            spins += 1;
            if spins > 2_000_000 {
                return Err(Error::Timeout);
            }
        }
    }

    /// Fill `buf` with random bytes.
    pub fn fill_bytes(&mut self, buf: &mut [u8]) -> Result<(), Error> {
        let mut i = 0;
        while i < buf.len() {
            let word = self.random_u32()?.to_le_bytes();
            let n = core::cmp::min(4, buf.len() - i);
            buf[i..i + n].copy_from_slice(&word[..n]);
            i += n;
        }
        Ok(())
    }

    /// Disable the TRNG peripheral (clock left enabled).
    pub fn disable(&mut self) {
        self.regs.ctl().modify(|_, w| w.trngen().clear_bit());
    }

    /// Release the peripheral.
    pub fn free(self) -> pac::Trng {
        self.regs
    }
}

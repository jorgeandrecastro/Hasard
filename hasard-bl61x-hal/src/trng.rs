//! TRNG (True Random Number Generator) of the BL616 SEC_ENG.
//!
//! Blocking reads of 32-byte entropy blocks from the SEC_ENG TRNG peripheral
//! (base `0x2000_4000`). The sequence follows the Bouffalo SDK `bflb_sec_trng`
//! driver: enable the SEC_ENG clock gate, enable TRNG, clear/trigger, wait for
//! not-busy, read DOUT0..7, clear and disable.
//!
//! This uses raw MMIO for SEC_ENG TRNG registers (the PAC currently does not
//! expose a `SEC_ENG` peripheral). The implementation checks clock gating,
//! reports timeouts, and fails on the TRNG health-test error bit.

use crate::pac;

/// TRNG errors.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Error {
    /// SEC_ENG clock gate is not enabled (would return stale data).
    ClockDisabled,
    /// TRNG busy did not clear before timeout.
    Timeout,
    /// TRNG health-test error (`ht_error`).
    HealthTest,
}

const SEC_ENG_BASE: usize = pac::memory_map::SEC_ENG_BASE;

const SE_TRNG_0_CTRL_0: usize = 0x200;
const SE_TRNG_0_DOUT_0: usize = 0x208;

const TRNG_BUSY: u32 = 1 << 0;
const TRNG_TRIG_1T: u32 = 1 << 1;
const TRNG_EN: u32 = 1 << 2;
const TRNG_DOUT_CLR_1T: u32 = 1 << 3;
const TRNG_HT_ERROR: u32 = 1 << 4;
const TRNG_INT_CLR_1T: u32 = 1 << 9;

const TIMEOUT_SPINS: u32 = 4_000_000;

#[inline(always)]
fn reg(offset: usize) -> *mut u32 {
    (SEC_ENG_BASE + offset) as *mut u32
}

#[inline(always)]
fn read(offset: usize) -> u32 {
    unsafe { core::ptr::read_volatile(reg(offset)) }
}

#[inline(always)]
fn write(offset: usize, val: u32) {
    unsafe { core::ptr::write_volatile(reg(offset), val) }
}

#[inline(always)]
fn rmw(offset: usize, f: impl FnOnce(u32) -> u32) {
    let v = read(offset);
    write(offset, f(v));
}

fn sec_eng_clock_enabled() -> bool {
    // GLB cgen_cfg1 bit 4 gates SEC_ENG on BL616 (SDK SEC_ENG_CLOCK_GATE_MASK).
    let glb = unsafe { &*pac::Glb::ptr() };
    glb.cgen_cfg1().read().cgen_s1_sec_eng().bit_is_set()
}

fn enable_sec_eng_clock() {
    let glb = unsafe { &*pac::Glb::ptr() };
    glb.cgen_cfg1().modify(|_, w| w.cgen_s1_sec_eng().set_bit());
}

fn wait_not_busy() -> Result<(), Error> {
    let mut spins: u32 = 0;
    while read(SE_TRNG_0_CTRL_0) & TRNG_BUSY != 0 {
        core::hint::spin_loop();
        spins = spins.wrapping_add(1);
        if spins > TIMEOUT_SPINS {
            return Err(Error::Timeout);
        }
    }
    Ok(())
}

/// TRNG handle.
///
/// Creating/using this enables the SEC_ENG clock gate (required for valid reads).
pub struct Trng {
    _priv: (),
}

impl Trng {
    /// Create a TRNG handle and enable the SEC_ENG clock gate.
    pub fn new() -> Self {
        enable_sec_eng_clock();
        Self { _priv: () }
    }

    /// Read 32 random bytes into `buf`.
    pub fn read_block(&mut self, buf: &mut [u8; 32]) -> Result<(), Error> {
        if !sec_eng_clock_enabled() {
            return Err(Error::ClockDisabled);
        }

        // Enable TRNG.
        rmw(SE_TRNG_0_CTRL_0, |v| v | TRNG_EN);
        // Clear interrupt/status.
        rmw(SE_TRNG_0_CTRL_0, |v| v | TRNG_INT_CLR_1T);

        // Busy will be set after trigger; small gap as in SDK.
        for _ in 0..4 {
            core::hint::spin_loop();
        }
        wait_not_busy()?;

        // Clear and trigger.
        rmw(SE_TRNG_0_CTRL_0, |v| v | TRNG_INT_CLR_1T);
        rmw(SE_TRNG_0_CTRL_0, |v| v | TRNG_TRIG_1T);

        for _ in 0..4 {
            core::hint::spin_loop();
        }
        wait_not_busy()?;

        let ctrl = read(SE_TRNG_0_CTRL_0);
        if ctrl & TRNG_HT_ERROR != 0 {
            // Best-effort cleanup before reporting.
            self.cleanup_after_read();
            return Err(Error::HealthTest);
        }

        // Copy TRNG value (little-endian words).
        for i in 0..8 {
            let word = read(SE_TRNG_0_DOUT_0 + i * 4);
            buf[i * 4..i * 4 + 4].copy_from_slice(&word.to_le_bytes());
        }

        self.cleanup_after_read();
        Ok(())
    }

    fn cleanup_after_read(&mut self) {
        // Clear trigger.
        rmw(SE_TRNG_0_CTRL_0, |v| v & !TRNG_TRIG_1T);
        // Clear dout.
        rmw(SE_TRNG_0_CTRL_0, |v| v | TRNG_DOUT_CLR_1T);
        rmw(SE_TRNG_0_CTRL_0, |v| v & !TRNG_DOUT_CLR_1T);
        // Disable TRNG.
        rmw(SE_TRNG_0_CTRL_0, |v| v & !TRNG_EN);
        // Clear interrupt.
        rmw(SE_TRNG_0_CTRL_0, |v| v | TRNG_INT_CLR_1T);
    }

    /// Fill `buf` with random bytes.
    pub fn fill_bytes(&mut self, buf: &mut [u8]) -> Result<(), Error> {
        let mut off = 0;
        while off < buf.len() {
            let mut block = [0u8; 32];
            self.read_block(&mut block)?;
            let n = core::cmp::min(32, buf.len() - off);
            buf[off..off + n].copy_from_slice(&block[..n]);
            off += n;
        }
        Ok(())
    }

    /// Read one random `u32`.
    pub fn random_u32(&mut self) -> Result<u32, Error> {
        let mut b = [0u8; 4];
        self.fill_bytes(&mut b)?;
        Ok(u32::from_le_bytes(b))
    }
}

impl Default for Trng {
    fn default() -> Self {
        Self::new()
    }
}

/// Global `hasard_crypto::driver::Rng` backed by the BL616 SEC_ENG TRNG.
///
/// Fills bytes by reading 32-byte TRNG blocks. Panics on TRNG error
/// (clock disabled / timeout / health-test failure), as a CSPRNG backend must
/// not silently return bad entropy.
#[cfg(feature = "crypto-rng")]
pub struct CryptoRng;

#[cfg(feature = "crypto-rng")]
impl hasard_crypto::driver::Rng for CryptoRng {
    fn fill_bytes(buf: &mut [u8]) {
        // SEC_ENG register access is not atomic; serialize.
        critical_section::with(|_| {
            let mut trng = Trng::new();
            if let Err(_e) = trng.fill_bytes(buf) {
                panic!("bl61x TRNG failed");
            }
        });
    }
}

#[cfg(feature = "crypto-rng")]
hasard_crypto::rng_impl!(CryptoRng);

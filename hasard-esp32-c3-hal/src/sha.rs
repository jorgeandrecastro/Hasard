//! SHA accelerator (SHA-256, one-shot, single block) for ESP32-C3.
//!
//! Minimal hardware-accelerated SHA-256: computes the digest of `data` (must
//! fit in one 64-byte block after padding, i.e. len <= 55). For longer inputs
//! use a software implementation for now.

use crate::pac;

/// SHA accelerator errors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Error {
    /// Input too long for this minimal one-block implementation.
    TooLong,
}

/// SHA-256 digest.
pub type Digest256 = [u8; 32];

fn regs() -> pac::SHA {
    unsafe { pac::SHA::steal() }
}

fn enable_clock() {
    let system = unsafe { pac::SYSTEM::steal() };
    system.perip_clk_en1().modify(|_, w| w.crypto_sha_clk_en().set_bit());
    system.perip_rst_en1().modify(|_, w| {
        w.crypto_sha_rst().clear_bit();
        w
    });
}

/// Compute SHA-256 of `data` (len <= 55).
pub fn sha256(data: &[u8]) -> Result<Digest256, Error> {
    if data.len() > 55 {
        return Err(Error::TooLong);
    }
    enable_clock();
    let sha = regs();
    // mode: 2 = SHA-256 on ESP32-C3
    sha.mode().write(|w| unsafe { w.mode().bits(2) });

    // build padded block (big-endian length in bits at end)
    let mut block = [0u8; 64];
    block[..data.len()].copy_from_slice(data);
    block[data.len()] = 0x80;
    let bit_len = (data.len() as u64) * 8;
    block[56..64].copy_from_slice(&bit_len.to_be_bytes());

    // write M memory as 16 words (native/LE word view, like esp-hal)
    for i in 0..16 {
        let mut w = [0u8; 4];
        w.copy_from_slice(&block[i * 4..i * 4 + 4]);
        let word = u32::from_le_bytes(w);
        unsafe { sha.m_mem(i).write(|r| r.bits(word)); }
    }

    sha.start().write(|w| unsafe { w.bits(1) });
    while sha.busy().read().bits() != 0 {}

    let mut out = [0u8; 32];
    for i in 0..8 {
        let word = sha.h_mem(i).read().bits();
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_le_bytes());
    }
    Ok(out)
}

//! Hardware RNG for ESP32-C3.
//!
//! Reads 32-bit random values from the `RNG` peripheral. On ESP32-C3 the
//! entropy source is hardware (SAR ADC noise); no clock enable is required.
//! For best entropy, keep RF/ADC active (Wi-Fi or ADC use). The values are
//! suitable for non-cryptographic use; evaluate before cryptographic use.

use crate::pac;

/// Hardware random number generator.
pub struct Rng {
    _private: (),
}

impl Rng {
    /// Creates an RNG handle.
    pub fn new() -> Self {
        Self { _private: () }
    }

    /// Returns one random 32-bit word.
    pub fn random(&self) -> u32 {
        let rng = unsafe { pac::RNG::steal() };
        rng.data().read().bits()
    }

    /// Fills `buf` with random bytes.
    pub fn read(&mut self, buf: &mut [u8]) {
        let mut i = 0;
        while i < buf.len() {
            let word = self.random().to_le_bytes();
            let n = core::cmp::min(4, buf.len() - i);
            buf[i..i + n].copy_from_slice(&word[..n]);
            i += n;
        }
    }
}

impl Default for Rng {
    fn default() -> Self {
        Self::new()
    }
}

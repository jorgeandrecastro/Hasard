//! CRC calculation unit for CH32V203.
//!
//! Fixed polynomial 0x04C11DB7 (Ethernet/MPEG-2), reset value 0xFFFF_FFFF,
//! 32-bit word input, no reflection / no final XOR (same as STM32 CRC).

use crate::pac;
use crate::rcc;

/// CRC peripheral handle.
pub struct Crc {
    regs: pac::crc::Crc,
}

impl Crc {
    /// Enable CRC clock and reset the accumulator to 0xFFFF_FFFF.
    pub fn new() -> Self {
        rcc::enable_crc();
        let regs = pac::CRC;
        regs.ctlr().write(|w| w.set_reset(true));
        Self { regs }
    }

    /// Reset the accumulator to 0xFFFF_FFFF.
    pub fn reset(&self) {
        self.regs.ctlr().write(|w| w.set_reset(true));
    }

    /// Feed one 32-bit word and return the updated CRC.
    pub fn feed_u32(&self, word: u32) -> u32 {
        self.regs.datar().write(|w| w.set_dr(word));
        self.regs.datar().read().dr()
    }

    /// Feed a slice of 32-bit words and return the final CRC.
    pub fn feed_u32s(&self, words: &[u32]) -> u32 {
        let mut crc = self.read();
        for &w in words {
            crc = self.feed_u32(w);
        }
        crc
    }

    /// Feed bytes as little-endian 32-bit words. Tail bytes (1..=3) are
    /// zero-extended in the high bytes of the last word.
    pub fn feed_bytes(&self, bytes: &[u8]) -> u32 {
        let mut chunks = bytes.chunks_exact(4);
        for chunk in &mut chunks {
            let word = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
            self.feed_u32(word);
        }
        let rem = chunks.remainder();
        if !rem.is_empty() {
            let mut last = [0u8; 4];
            last[..rem.len()].copy_from_slice(rem);
            self.feed_u32(u32::from_le_bytes(last));
        }
        self.read()
    }

    /// Read current CRC value without modifying it.
    pub fn read(&self) -> u32 {
        self.regs.datar().read().dr()
    }

    /// Read/write the independent 8-bit data register (IDR), not part of CRC.
    pub fn read_idr(&self) -> u8 {
        self.regs.idatar().read().idr()
    }

    /// Read/write the independent 8-bit data register (IDR), not part of CRC.
    pub fn write_idr(&self, v: u8) {
        self.regs.idatar().write(|w| w.set_idr(v));
    }
}

impl Default for Crc {
    fn default() -> Self {
        Self::new()
    }
}

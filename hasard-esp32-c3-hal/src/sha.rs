//! SHA accelerator (SHA-256) for ESP32-C3.
//!
//! Hardware-accelerated SHA-256 with streaming (`update`/`finish`), any input
//! length. The peripheral is used only during block processing; `Sha256` holds
//! the software-side state (partial block, bit length, running digest) so it
//! does not monopolize the SHA engine between calls.

use crate::pac;

/// SHA accelerator errors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Error {}

/// SHA-256 digest.
pub type Digest256 = [u8; 32];

fn regs() -> pac::SHA {
    unsafe { pac::SHA::steal() }
}

fn enable_clock() {
    let system = unsafe { pac::SYSTEM::steal() };
    system.perip_clk_en1().modify(|_, w| w.crypto_sha_clk_en().set_bit());
    system.perip_rst_en1().modify(|_, w| w.crypto_sha_rst().clear_bit());
}

/// Streaming SHA-256.
#[derive(Clone, Copy)]
pub struct Sha256 {
    buf: [u8; 64],
    buflen: usize,
    bit_len: u64,
    /// Running digest (8 big-endian words) after each full block; None before first.
    h: Option<[u32; 8]>,
}

impl Sha256 {
    pub fn new() -> Self {
        Self {
            buf: [0; 64],
            buflen: 0,
            bit_len: 0,
            h: None,
        }
    }

    pub fn update(&mut self, mut data: &[u8]) {
        if data.is_empty() {
            return;
        }
        self.bit_len = self.bit_len.wrapping_add((data.len() as u64) * 8);
        if self.buflen > 0 {
            let need = 64 - self.buflen;
            if data.len() < need {
                self.buf[self.buflen..self.buflen + data.len()].copy_from_slice(data);
                self.buflen += data.len();
                return;
            }
            self.buf[self.buflen..].copy_from_slice(&data[..need]);
            let block = self.buf;
            self.process_block(&block);
            self.buflen = 0;
            data = &data[need..];
        }
        while data.len() >= 64 {
            let mut block = [0u8; 64];
            block.copy_from_slice(&data[..64]);
            self.process_block(&block);
            data = &data[64..];
        }
        if !data.is_empty() {
            self.buf[..data.len()].copy_from_slice(data);
            self.buflen = data.len();
        }
    }

    pub fn finish(mut self) -> Digest256 {
        // padding
        let mut block = [0u8; 64];
        block[..self.buflen].copy_from_slice(&self.buf[..self.buflen]);
        block[self.buflen] = 0x80;
        if self.buflen >= 56 {
            self.process_block(&block);
            block = [0u8; 64];
        }
        block[56..64].copy_from_slice(&self.bit_len.to_be_bytes());
        self.process_block(&block);
        let h = self.h.unwrap_or_else(|| {
            // empty message: process a single padding block (already done above),
            // but h should be set; just in case
            [0u32; 8]
        });
        let mut out = [0u8; 32];
        for i in 0..8 {
            out[i * 4..i * 4 + 4].copy_from_slice(&h[i].to_le_bytes());
        }
        out
    }

    fn process_block(&mut self, block: &[u8; 64]) {
        enable_clock();
        let sha = regs();
        // Mode + (for continue) restore previous state, before loading M and starting.
        sha.mode().write(|w| unsafe { w.mode().bits(2) }); // SHA-256
        if let Some(h) = self.h {
            for i in 0..8 {
                unsafe { sha.h_mem(i).write(|r| r.bits(h[i])); }
            }
        }
        // write M (native LE word mapping, as validated in one-shot)
        for i in 0..16 {
            let mut w = [0u8; 4];
            w.copy_from_slice(&block[i * 4..i * 4 + 4]);
            let word = u32::from_le_bytes(w);
            unsafe { sha.m_mem(i).write(|r| r.bits(word)); }
        }
        if self.h.is_some() {
            sha.continue_().write(|w| unsafe { w.bits(1) });
        } else {
            sha.start().write(|w| unsafe { w.bits(1) });
        }
        while sha.busy().read().bits() != 0 {}
        let mut h = [0u32; 8];
        for i in 0..8 {
            h[i] = sha.h_mem(i).read().bits();
        }
        self.h = Some(h);
    }
}

impl Default for Sha256 {
    fn default() -> Self {
        Self::new()
    }
}

/// One-shot SHA-256.
pub fn sha256(data: &[u8]) -> Result<Digest256, Error> {
    let mut s = Sha256::new();
    s.update(data);
    Ok(s.finish())
}

#[cfg(feature = "crypto")]
mod crypto_driver {
    use super::Sha256;

    struct Driver;

    impl hasard_crypto::driver::Sha256 for Driver {
        type Context = Sha256;

        fn init() -> Self::Context {
            Sha256::new()
        }

        fn update(ctx: &mut Self::Context, data: &[u8]) {
            ctx.update(data);
        }

        fn finalize(ctx: Self::Context, out: &mut [u8; 32]) {
            out.copy_from_slice(&ctx.finish());
        }
    }

    hasard_crypto::sha256_impl!(Driver);

    const _: () = {
        // Default Sha256 context is 128 bytes / align 16 on 32-bit targets.
        assert!(core::mem::size_of::<Sha256>() <= 128);
        assert!(core::mem::align_of::<Sha256>() <= 16);
    };
}

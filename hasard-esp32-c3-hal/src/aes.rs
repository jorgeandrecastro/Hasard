//! AES accelerator (AES-128/256, ECB) for ESP32-C3.
//!
//! Hardware-accelerated single-block encrypt/decrypt. The peripheral is used
//! only during the operation (no DMA).

use crate::pac;

/// AES errors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Error {
    InvalidKeyLength,
}

fn regs() -> pac::AES {
    unsafe { pac::AES::steal() }
}

fn enable_clock() {
    let system = unsafe { pac::SYSTEM::steal() };
    system.perip_clk_en1().modify(|_, w| w.crypto_aes_clk_en().set_bit());
    system.perip_rst_en1().modify(|_, w| w.crypto_aes_rst().clear_bit());
}

fn write_words(dst: impl Fn(usize) -> pac::aes::KEY, src: &[u8]) {
    for (i, chunk) in src.chunks(4).enumerate() {
        let mut b = [0u8; 4];
        b.copy_from_slice(chunk);
        unsafe { dst(i).write(|w| w.bits(u32::from_le_bytes(b))); }
    }
}

fn write_text_in(src: &[u8; 16]) {
    let r = regs();
    for (i, chunk) in src.chunks(4).enumerate() {
        let mut b = [0u8; 4];
        b.copy_from_slice(chunk);
        unsafe { r.text_in(i).write(|w| w.bits(u32::from_le_bytes(b))); }
    }
}

fn read_text_out(dst: &mut [u8; 16]) {
    let r = regs();
    for i in 0..4 {
        let w = r.text_out(i).read().bits().to_le_bytes();
        dst[i * 4..i * 4 + 4].copy_from_slice(&w);
    }
}

/// Run one AES-ECB block. `mode`: 0=AES-128 enc, 1=AES-192 enc, 2=AES-256 enc, 4=dec128,5=dec192,6=dec256.
fn process(block: &mut [u8; 16], key: &[u8], mode: u8) -> Result<(), Error> {
    match key.len() {
        16 | 24 | 32 => {}
        _ => return Err(Error::InvalidKeyLength),
    }
    enable_clock();
    let r = regs();
    r.mode().write(|w| unsafe { w.mode().bits(mode) });
    // key
    for (i, chunk) in key.chunks(4).enumerate() {
        let mut b = [0u8; 4];
        b.copy_from_slice(chunk);
        unsafe { r.key(i).write(|w| w.bits(u32::from_le_bytes(b))); }
    }
    // zero remaining key words
    for i in (key.len() / 4)..8 {
        unsafe { r.key(i).write(|w| w.bits(0)); }
    }
    write_text_in(block);
    // trigger
    r.trigger().write(|w| w.trigger().set_bit());
    while r.state().read().bits() != 0 {}
    read_text_out(block);
    Ok(())
}

/// AES-128 ECB block cipher.
pub struct Aes128 {
    key: [u8; 16],
}

impl Aes128 {
    pub fn new(key: &[u8; 16]) -> Self { Self { key: *key } }
    pub fn encrypt_block(&self, block: &mut [u8; 16]) {
        let _ = process(block, &self.key, 0);
    }
    pub fn decrypt_block(&self, block: &mut [u8; 16]) {
        let _ = process(block, &self.key, 4);
    }
}

/// AES-256 ECB block cipher.
pub struct Aes256 {
    key: [u8; 32],
}

impl Aes256 {
    pub fn new(key: &[u8; 32]) -> Self { Self { key: *key } }
    pub fn encrypt_block(&self, block: &mut [u8; 16]) {
        let _ = process(block, &self.key, 2);
    }
    pub fn decrypt_block(&self, block: &mut [u8; 16]) {
        let _ = process(block, &self.key, 6);
    }
}

#[cfg(feature = "crypto")]
mod crypto_driver {
    use super::{Aes128, Aes256};
    use hasard_crypto::driver::InOutBuf;

    #[derive(Clone)]
    struct Aes128Ctx { key: [u8; 16] }
    struct Aes128Driver;
    impl hasard_crypto::driver::Aes128Ecb for Aes128Driver {
        type Context = Aes128Ctx;
        fn init(key: &[u8; 16]) -> Self::Context { Aes128Ctx { key: *key } }
        fn encrypt_blocks(ctx: &Self::Context, blocks: InOutBuf<'_, '_, u8>) {
            let out = blocks.into_out_with_copied_in();
            for chunk in out.chunks_exact_mut(16) {
                let b: &mut [u8; 16] = chunk.try_into().unwrap();
                Aes128::new(&ctx.key).encrypt_block(b);
            }
        }
        fn decrypt_blocks(ctx: &Self::Context, blocks: InOutBuf<'_, '_, u8>) {
            let out = blocks.into_out_with_copied_in();
            for chunk in out.chunks_exact_mut(16) {
                let b: &mut [u8; 16] = chunk.try_into().unwrap();
                Aes128::new(&ctx.key).decrypt_block(b);
            }
        }
    }
    hasard_crypto::aes128_ecb_impl!(Aes128Driver);

    #[derive(Clone)]
    struct Aes256Ctx { key: [u8; 32] }
    struct Aes256Driver;
    impl hasard_crypto::driver::Aes256Ecb for Aes256Driver {
        type Context = Aes256Ctx;
        fn init(key: &[u8; 32]) -> Self::Context { Aes256Ctx { key: *key } }
        fn encrypt_blocks(ctx: &Self::Context, blocks: InOutBuf<'_, '_, u8>) {
            let out = blocks.into_out_with_copied_in();
            for chunk in out.chunks_exact_mut(16) {
                let b: &mut [u8; 16] = chunk.try_into().unwrap();
                Aes256::new(&ctx.key).encrypt_block(b);
            }
        }
        fn decrypt_blocks(ctx: &Self::Context, blocks: InOutBuf<'_, '_, u8>) {
            let out = blocks.into_out_with_copied_in();
            for chunk in out.chunks_exact_mut(16) {
                let b: &mut [u8; 16] = chunk.try_into().unwrap();
                Aes256::new(&ctx.key).decrypt_block(b);
            }
        }
    }
    hasard_crypto::aes256_ecb_impl!(Aes256Driver);

    const _: () = {
        assert!(core::mem::size_of::<Aes128Ctx>() <= 384);
        assert!(core::mem::align_of::<Aes128Ctx>() <= 16);
        assert!(core::mem::size_of::<Aes256Ctx>() <= 384);
        assert!(core::mem::align_of::<Aes256Ctx>() <= 16);
    };
}

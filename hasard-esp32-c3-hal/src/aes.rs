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
    for (i, chunk) in key.chunks(4).enumerate() {
        let mut b = [0u8; 4];
        b.copy_from_slice(chunk);
        unsafe { r.key(i).write(|w| w.bits(u32::from_le_bytes(b))); }
    }
    for i in (key.len() / 4)..8 {
        unsafe { r.key(i).write(|w| w.bits(0)); }
    }
    write_text_in(block);
    r.trigger().write(|w| w.trigger().set_bit());
    while r.state().read().bits() != 0 {}
    read_text_out(block);
    Ok(())
}

fn encrypt_block_raw(block: &mut [u8; 16], key: &[u8]) {
    let mode = match key.len() { 16 => 0, 32 => 2, 24 => 1, _ => return };
    let _ = process(block, key, mode);
}
fn decrypt_block_raw(block: &mut [u8; 16], key: &[u8]) {
    let mode = match key.len() { 16 => 4, 32 => 6, 24 => 5, _ => return };
    let _ = process(block, key, mode);
}

fn xor_block(dst: &mut [u8; 16], src: &[u8; 16]) {
    for i in 0..16 { dst[i] ^= src[i]; }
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

/// AES-128 CBC.
#[derive(Clone)]
pub struct Aes128CbcEnc { key: [u8;16], iv: [u8;16] }
impl Aes128CbcEnc {
    pub fn new(key: &[u8;16], iv: &[u8;16]) -> Self { Self { key:*key, iv:*iv } }
    pub fn encrypt_blocks(&mut self, blocks: &mut [u8]) {
        for chunk in blocks.chunks_exact_mut(16) {
            let b: &mut [u8;16] = chunk.try_into().unwrap();
            xor_block(b, &self.iv);
            encrypt_block_raw(b, &self.key);
            self.iv = *b;
        }
    }
}
#[derive(Clone)]
pub struct Aes128CbcDec { key: [u8;16], iv: [u8;16] }
impl Aes128CbcDec {
    pub fn new(key: &[u8;16], iv: &[u8;16]) -> Self { Self { key:*key, iv:*iv } }
    pub fn decrypt_blocks(&mut self, blocks: &mut [u8]) {
        for chunk in blocks.chunks_exact_mut(16) {
            let b: &mut [u8;16] = chunk.try_into().unwrap();
            let next_iv = *b;
            decrypt_block_raw(b, &self.key);
            xor_block(b, &self.iv);
            self.iv = next_iv;
        }
    }
}

/// AES-256 CBC.
#[derive(Clone)]
pub struct Aes256CbcEnc { key: [u8;32], iv: [u8;16] }
impl Aes256CbcEnc {
    pub fn new(key: &[u8;32], iv: &[u8;16]) -> Self { Self { key:*key, iv:*iv } }
    pub fn encrypt_blocks(&mut self, blocks: &mut [u8]) {
        for chunk in blocks.chunks_exact_mut(16) {
            let b: &mut [u8;16] = chunk.try_into().unwrap();
            xor_block(b, &self.iv);
            encrypt_block_raw(b, &self.key);
            self.iv = *b;
        }
    }
}
#[derive(Clone)]
pub struct Aes256CbcDec { key: [u8;32], iv: [u8;16] }
impl Aes256CbcDec {
    pub fn new(key: &[u8;32], iv: &[u8;16]) -> Self { Self { key:*key, iv:*iv } }
    pub fn decrypt_blocks(&mut self, blocks: &mut [u8]) {
        for chunk in blocks.chunks_exact_mut(16) {
            let b: &mut [u8;16] = chunk.try_into().unwrap();
            let next_iv = *b;
            decrypt_block_raw(b, &self.key);
            xor_block(b, &self.iv);
            self.iv = next_iv;
        }
    }
}

/// AES-128 CTR (big-endian counter increment on full 128-bit block).
#[derive(Clone)]
pub struct Aes128Ctr { key: [u8;16], counter: [u8;16], keystream: [u8;16], pos: usize }
impl Aes128Ctr {
    pub fn new(key: &[u8;16], iv: &[u8;16]) -> Self { Self { key:*key, counter:*iv, keystream:[0;16], pos:16 } }
    pub fn apply_keystream(&mut self, buf: &mut [u8]) {
        for b in buf.iter_mut() {
            if self.pos >= 16 {
                let mut block = self.counter;
                encrypt_block_raw(&mut block, &self.key);
                self.keystream = block;
                self.pos = 0;
                // increment counter (big-endian)
                for i in (0..16).rev() {
                    let (v,c) = self.counter[i].overflowing_add(1);
                    self.counter[i] = v;
                    if !c { break; }
                }
            }
            *b ^= self.keystream[self.pos];
            self.pos += 1;
        }
    }
}

/// AES-256 CTR.
#[derive(Clone)]
pub struct Aes256Ctr { key: [u8;32], counter: [u8;16], keystream: [u8;16], pos: usize }
impl Aes256Ctr {
    pub fn new(key: &[u8;32], iv: &[u8;16]) -> Self { Self { key:*key, counter:*iv, keystream:[0;16], pos:16 } }
    pub fn apply_keystream(&mut self, buf: &mut [u8]) {
        for b in buf.iter_mut() {
            if self.pos >= 16 {
                let mut block = self.counter;
                encrypt_block_raw(&mut block, &self.key);
                self.keystream = block;
                self.pos = 0;
                for i in (0..16).rev() {
                    let (v,c) = self.counter[i].overflowing_add(1);
                    self.counter[i] = v;
                    if !c { break; }
                }
            }
            *b ^= self.keystream[self.pos];
            self.pos += 1;
        }
    }
}

#[cfg(feature = "crypto")]
mod crypto_driver {
    use super::{Aes128, Aes256, Aes128CbcEnc, Aes128CbcDec, Aes256CbcEnc, Aes256CbcDec, Aes128Ctr, Aes256Ctr};
    use hasard_crypto::driver::InOutBuf;

    #[derive(Clone)]
    struct Aes128Ctx { key: [u8; 16] }
    struct Aes128Driver;
    impl hasard_crypto::driver::Aes128Ecb for Aes128Driver {
        type Context = Aes128Ctx;
        fn init(key: &[u8; 16]) -> Self::Context { Aes128Ctx { key: *key } }
        fn encrypt_blocks(ctx: &Self::Context, blocks: InOutBuf<'_, '_, u8>) {
            let out = blocks.into_out_with_copied_in();
            for chunk in out.chunks_exact_mut(16) { let b: &mut [u8;16]=chunk.try_into().unwrap(); Aes128::new(&ctx.key).encrypt_block(b); }
        }
        fn decrypt_blocks(ctx: &Self::Context, blocks: InOutBuf<'_, '_, u8>) {
            let out = blocks.into_out_with_copied_in();
            for chunk in out.chunks_exact_mut(16) { let b: &mut [u8;16]=chunk.try_into().unwrap(); Aes128::new(&ctx.key).decrypt_block(b); }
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
            for chunk in out.chunks_exact_mut(16) { let b: &mut [u8;16]=chunk.try_into().unwrap(); Aes256::new(&ctx.key).encrypt_block(b); }
        }
        fn decrypt_blocks(ctx: &Self::Context, blocks: InOutBuf<'_, '_, u8>) {
            let out = blocks.into_out_with_copied_in();
            for chunk in out.chunks_exact_mut(16) { let b: &mut [u8;16]=chunk.try_into().unwrap(); Aes256::new(&ctx.key).decrypt_block(b); }
        }
    }
    hasard_crypto::aes256_ecb_impl!(Aes256Driver);

    struct Aes128CbcDriver;
    impl hasard_crypto::driver::Aes128Cbc for Aes128CbcDriver {
        type EncryptContext = Aes128CbcEnc;
        type DecryptContext = Aes128CbcDec;
        fn encrypt_init(key: &[u8;16], iv: &[u8;16]) -> Self::EncryptContext { Aes128CbcEnc::new(key, iv) }
        fn decrypt_init(key: &[u8;16], iv: &[u8;16]) -> Self::DecryptContext { Aes128CbcDec::new(key, iv) }
        fn encrypt_blocks(ctx: &mut Self::EncryptContext, blocks: InOutBuf<'_, '_, u8>) { ctx.encrypt_blocks(blocks.into_out_with_copied_in()); }
        fn decrypt_blocks(ctx: &mut Self::DecryptContext, blocks: InOutBuf<'_, '_, u8>) { ctx.decrypt_blocks(blocks.into_out_with_copied_in()); }
    }
    hasard_crypto::aes128_cbc_impl!(Aes128CbcDriver);

    struct Aes256CbcDriver;
    impl hasard_crypto::driver::Aes256Cbc for Aes256CbcDriver {
        type EncryptContext = Aes256CbcEnc;
        type DecryptContext = Aes256CbcDec;
        fn encrypt_init(key: &[u8;32], iv: &[u8;16]) -> Self::EncryptContext { Aes256CbcEnc::new(key, iv) }
        fn decrypt_init(key: &[u8;32], iv: &[u8;16]) -> Self::DecryptContext { Aes256CbcDec::new(key, iv) }
        fn encrypt_blocks(ctx: &mut Self::EncryptContext, blocks: InOutBuf<'_, '_, u8>) { ctx.encrypt_blocks(blocks.into_out_with_copied_in()); }
        fn decrypt_blocks(ctx: &mut Self::DecryptContext, blocks: InOutBuf<'_, '_, u8>) { ctx.decrypt_blocks(blocks.into_out_with_copied_in()); }
    }
    hasard_crypto::aes256_cbc_impl!(Aes256CbcDriver);

    struct Aes128CtrDriver;
    impl hasard_crypto::driver::Aes128Ctr for Aes128CtrDriver {
        type Context = Aes128Ctr;
        fn init(key: &[u8;16], iv: &[u8;16]) -> Self::Context { Aes128Ctr::new(key, iv) }
        fn apply_keystream(ctx: &mut Self::Context, buf: InOutBuf<'_, '_, u8>) { ctx.apply_keystream(buf.into_out_with_copied_in()); }
    }
    hasard_crypto::aes128_ctr_impl!(Aes128CtrDriver);

    struct Aes256CtrDriver;
    impl hasard_crypto::driver::Aes256Ctr for Aes256CtrDriver {
        type Context = Aes256Ctr;
        fn init(key: &[u8;32], iv: &[u8;16]) -> Self::Context { Aes256Ctr::new(key, iv) }
        fn apply_keystream(ctx: &mut Self::Context, buf: InOutBuf<'_, '_, u8>) { ctx.apply_keystream(buf.into_out_with_copied_in()); }
    }
    hasard_crypto::aes256_ctr_impl!(Aes256CtrDriver);

    const _: () = {
        assert!(core::mem::size_of::<Aes128Ctx>() <= 384);
        assert!(core::mem::align_of::<Aes128Ctx>() <= 16);
        assert!(core::mem::size_of::<Aes256Ctx>() <= 384);
        assert!(core::mem::align_of::<Aes256Ctx>() <= 16);
        assert!(core::mem::size_of::<Aes128CbcEnc>() <= 400);
        assert!(core::mem::size_of::<Aes256CbcEnc>() <= 528);
        assert!(core::mem::size_of::<Aes128Ctr>() <= 432);
        assert!(core::mem::size_of::<Aes256Ctr>() <= 432);
    };
}

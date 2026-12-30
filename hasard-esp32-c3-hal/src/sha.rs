//! SHA accelerator (SHA-1 / SHA-224 / SHA-256) for ESP32-C3.
//!
//! Hardware-accelerated streaming hashes, any input length. The peripheral is
//! used only during block processing; the context holds only software-side state
//! (partial block, bit length, running digest) so it does not monopolize the SHA
//! engine between calls.

use crate::pac;

/// SHA accelerator errors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Error {}

/// SHA-256 digest.
pub type Digest256 = [u8; 32];
/// SHA-224 digest.
pub type Digest224 = [u8; 28];
/// SHA-1 digest.
pub type Digest160 = [u8; 20];

fn regs() -> pac::SHA {
    unsafe { pac::SHA::steal() }
}

fn enable_clock() {
    let system = unsafe { pac::SYSTEM::steal() };
    system.perip_clk_en1().modify(|_, w| w.crypto_sha_clk_en().set_bit());
    system.perip_rst_en1().modify(|_, w| w.crypto_sha_rst().clear_bit());
}

#[derive(Clone, Copy)]
struct Engine<const N: usize> {
    buf: [u8; 64],
    buflen: usize,
    bit_len: u64,
    /// Running digest words after each full block; None before first.
    h: Option<[u32; 8]>,
    /// Typical SHA MODE register value (SHA-1=0, SHA-224=1, SHA-256=2).
    mode: u8,
}

impl<const N: usize> Engine<N> {
    const fn new(mode: u8) -> Self {
        Self {
            buf: [0; 64],
            buflen: 0,
            bit_len: 0,
            h: None,
            mode,
        }
    }

    fn update(&mut self, mut data: &[u8]) {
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

    fn finish(mut self) -> [u8; N] {
        let mut block = [0u8; 64];
        block[..self.buflen].copy_from_slice(&self.buf[..self.buflen]);
        block[self.buflen] = 0x80;
        if self.buflen >= 56 {
            self.process_block(&block);
            block = [0u8; 64];
        }
        block[56..64].copy_from_slice(&self.bit_len.to_be_bytes());
        self.process_block(&block);
        let h = self.h.unwrap_or([0u32; 8]);
        let mut out = [0u8; N];
        let mut i = 0;
        while i * 4 < N {
            let bytes = h[i].to_le_bytes();
            let take = core::cmp::min(4, N - i * 4);
            out[i * 4..i * 4 + take].copy_from_slice(&bytes[..take]);
            i += 1;
        }
        out
    }

    fn process_block(&mut self, block: &[u8; 64]) {
        enable_clock();
        let sha = regs();
        // Mode + (for continue) restore previous state, before loading M and starting.
        sha.mode().write(|w| unsafe { w.mode().bits(self.mode) });
        if let Some(h) = self.h {
            for (i, &word) in h.iter().enumerate() {
                unsafe {
                    sha.h_mem(i).write(|r| r.bits(word));
                }
            }
        }
        // write M (native LE word mapping, as validated on hardware)
        for i in 0..16 {
            let mut w = [0u8; 4];
            w.copy_from_slice(&block[i * 4..i * 4 + 4]);
            let word = u32::from_le_bytes(w);
            unsafe {
                sha.m_mem(i).write(|r| r.bits(word));
            }
        }
        if self.h.is_some() {
            sha.continue_().write(|w| unsafe { w.bits(1) });
        } else {
            sha.start().write(|w| unsafe { w.bits(1) });
        }
        while sha.busy().read().bits() != 0 {}
        let mut h = [0u32; 8];
        for (i, word) in h.iter_mut().enumerate() {
            *word = sha.h_mem(i).read().bits();
        }
        self.h = Some(h);
    }
}

macro_rules! impl_sha {
    ($name:ident, $digest:ty, $n:expr, $mode:expr, $oneshot:ident, $doc:literal) => {
        #[doc = $doc]
        #[derive(Clone, Copy)]
        pub struct $name(Engine<$n>);

        impl $name {
            pub fn new() -> Self {
                Self(Engine::new($mode))
            }
            pub fn update(&mut self, data: &[u8]) {
                self.0.update(data)
            }
            pub fn finish(self) -> $digest {
                self.0.finish()
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        #[doc = $doc]
        pub fn $oneshot(data: &[u8]) -> Result<$digest, Error> {
            let mut s = $name::new();
            s.update(data);
            Ok(s.finish())
        }
    };
}

impl_sha!(Sha1, Digest160, 20, 0, sha1, "Streaming SHA-1 (hardware-accelerated).");
impl_sha!(
    Sha224,
    Digest224,
    28,
    1,
    sha224,
    "Streaming SHA-224 (hardware-accelerated)."
);
impl_sha!(
    Sha256,
    Digest256,
    32,
    2,
    sha256,
    "Streaming SHA-256 (hardware-accelerated)."
);

#[derive(Clone, Copy)]
pub struct HmacSha256 {
    inner: Sha256,
    opad_key: [u8; 64],
}
impl HmacSha256 {
    pub fn new(key: &[u8]) -> Self {
        let mut k = [0u8; 64];
        if key.len() > 64 {
            let d = sha256(key).unwrap_or([0u8; 32]);
            k[..32].copy_from_slice(&d);
        } else {
            k[..key.len()].copy_from_slice(key);
        }
        let mut ipad = [0u8; 64];
        let mut opad = [0u8; 64];
        for i in 0..64 {
            ipad[i] = k[i] ^ 0x36;
            opad[i] = k[i] ^ 0x5c;
        }
        let mut inner = Sha256::new();
        inner.update(&ipad);
        Self { inner, opad_key: opad }
    }
    pub fn update(&mut self, data: &[u8]) {
        self.inner.update(data);
    }
    pub fn finalize(self) -> [u8; 32] {
        let inner = self.inner.finish();
        let mut outer = Sha256::new();
        outer.update(&self.opad_key);
        outer.update(&inner);
        outer.finish()
    }
}

#[derive(Clone, Copy)]
pub struct HmacSha1 {
    inner: Sha1,
    opad_key: [u8; 64],
}
impl HmacSha1 {
    pub fn new(key: &[u8]) -> Self {
        let mut k = [0u8; 64];
        if key.len() > 64 {
            let d = sha1(key).unwrap_or([0u8; 20]);
            k[..20].copy_from_slice(&d);
        } else {
            k[..key.len()].copy_from_slice(key);
        }
        let mut ipad = [0u8; 64];
        let mut opad = [0u8; 64];
        for i in 0..64 {
            ipad[i] = k[i] ^ 0x36;
            opad[i] = k[i] ^ 0x5c;
        }
        let mut inner = Sha1::new();
        inner.update(&ipad);
        Self { inner, opad_key: opad }
    }
    pub fn update(&mut self, data: &[u8]) {
        self.inner.update(data);
    }
    pub fn finalize(self) -> [u8; 20] {
        let inner = self.inner.finish();
        let mut outer = Sha1::new();
        outer.update(&self.opad_key);
        outer.update(&inner);
        outer.finish()
    }
}

#[derive(Clone, Copy)]
pub struct HmacSha224 {
    inner: Sha224,
    opad_key: [u8; 64],
}
impl HmacSha224 {
    pub fn new(key: &[u8]) -> Self {
        let mut k = [0u8; 64];
        if key.len() > 64 {
            let d = sha224(key).unwrap_or([0u8; 28]);
            k[..28].copy_from_slice(&d);
        } else {
            k[..key.len()].copy_from_slice(key);
        }
        let mut ipad = [0u8; 64];
        let mut opad = [0u8; 64];
        for i in 0..64 {
            ipad[i] = k[i] ^ 0x36;
            opad[i] = k[i] ^ 0x5c;
        }
        let mut inner = Sha224::new();
        inner.update(&ipad);
        Self { inner, opad_key: opad }
    }
    pub fn update(&mut self, data: &[u8]) {
        self.inner.update(data);
    }
    pub fn finalize(self) -> [u8; 28] {
        let inner = self.inner.finish();
        let mut outer = Sha224::new();
        outer.update(&self.opad_key);
        outer.update(&inner);
        outer.finish()
    }
}

#[cfg(feature = "crypto")]
mod crypto_driver {
    use super::{Sha1, Sha224, Sha256};

    struct Sha1Driver;
    impl hasard_crypto::driver::Sha1 for Sha1Driver {
        type Context = Sha1;
        fn init() -> Self::Context {
            Sha1::new()
        }
        fn update(ctx: &mut Self::Context, data: &[u8]) {
            ctx.update(data);
        }
        fn finalize(ctx: Self::Context, out: &mut [u8; 20]) {
            out.copy_from_slice(&ctx.finish());
        }
    }
    hasard_crypto::sha1_impl!(Sha1Driver);

    struct Sha224Driver;
    impl hasard_crypto::driver::Sha224 for Sha224Driver {
        type Context = Sha224;
        fn init() -> Self::Context {
            Sha224::new()
        }
        fn update(ctx: &mut Self::Context, data: &[u8]) {
            ctx.update(data);
        }
        fn finalize(ctx: Self::Context, out: &mut [u8; 28]) {
            out.copy_from_slice(&ctx.finish());
        }
    }
    hasard_crypto::sha224_impl!(Sha224Driver);

    struct Sha256Driver;
    impl hasard_crypto::driver::Sha256 for Sha256Driver {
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
    hasard_crypto::sha256_impl!(Sha256Driver);

    struct HmacSha1Driver;
    impl hasard_crypto::driver::HmacSha1 for HmacSha1Driver {
        type Context = super::HmacSha1;
        fn init(key: &[u8]) -> Self::Context {
            super::HmacSha1::new(key)
        }
        fn update(ctx: &mut Self::Context, data: &[u8]) {
            ctx.update(data);
        }
        fn finalize(ctx: Self::Context, out: &mut [u8; 20]) {
            out.copy_from_slice(&ctx.finalize());
        }
    }
    hasard_crypto::hmac_sha1_impl!(HmacSha1Driver);

    struct HmacSha224Driver;
    impl hasard_crypto::driver::HmacSha224 for HmacSha224Driver {
        type Context = super::HmacSha224;
        fn init(key: &[u8]) -> Self::Context {
            super::HmacSha224::new(key)
        }
        fn update(ctx: &mut Self::Context, data: &[u8]) {
            ctx.update(data);
        }
        fn finalize(ctx: Self::Context, out: &mut [u8; 28]) {
            out.copy_from_slice(&ctx.finalize());
        }
    }
    hasard_crypto::hmac_sha224_impl!(HmacSha224Driver);

    struct HmacSha256Driver;
    impl hasard_crypto::driver::HmacSha256 for HmacSha256Driver {
        type Context = super::HmacSha256;
        fn init(key: &[u8]) -> Self::Context {
            super::HmacSha256::new(key)
        }
        fn update(ctx: &mut Self::Context, data: &[u8]) {
            ctx.update(data);
        }
        fn finalize(ctx: Self::Context, out: &mut [u8; 32]) {
            out.copy_from_slice(&ctx.finalize());
        }
    }
    hasard_crypto::hmac_sha256_impl!(HmacSha256Driver);

    const _: () = {
        assert!(core::mem::size_of::<Sha1>() <= 128);
        assert!(core::mem::align_of::<Sha1>() <= 16);
        assert!(core::mem::size_of::<Sha224>() <= 128);
        assert!(core::mem::align_of::<Sha224>() <= 16);
        assert!(core::mem::size_of::<Sha256>() <= 128);
        assert!(core::mem::align_of::<Sha256>() <= 16);
        // HMAC contexts are larger (sha state + opad) but must fit trait limits
        assert!(core::mem::size_of::<super::HmacSha256>() <= 512);
        assert!(core::mem::align_of::<super::HmacSha256>() <= 16);
        assert!(core::mem::size_of::<super::HmacSha1>() <= 512);
        assert!(core::mem::size_of::<super::HmacSha224>() <= 512);
    };
}

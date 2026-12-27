//! `hasard-crypto` driver registrations for BL616 SEC_ENG (RNG/SHA/AES-GCM).

use hasard_crypto::driver::{Aes128Gcm, Error, InOutBuf, Sha1, Sha224, Sha256};

use crate::aes::{Aes as HwAes, KeyBits, Mode};
use crate::gmac::Gmac as HwGmac;
use crate::sha::{Sha, ShaMode, Sha256 as HwSha256};

fn map_aes(_: crate::aes::Error) -> Error { Error::HardwareError }
fn map_gmac(_: crate::gmac::Error) -> Error { Error::HardwareError }

#[derive(Clone, Copy)]
pub struct Sha256Ctx { inner: HwSha256 }
struct Sha256Driver;
impl Sha256 for Sha256Driver {
    type Context = Sha256Ctx;
    fn init() -> Self::Context { Sha256Ctx { inner: HwSha256::new() } }
    fn update(ctx: &mut Self::Context, data: &[u8]) { let _ = ctx.inner.update(data); }
    fn finalize(ctx: Self::Context, out: &mut [u8; 32]) { let _ = ctx.inner.finish(out); }
}
hasard_crypto::sha256_impl!(Sha256Driver);

#[derive(Clone, Copy)]
pub struct Sha1Ctx { inner: Sha }
struct Sha1Driver;
impl Sha1 for Sha1Driver {
    type Context = Sha1Ctx;
    fn init() -> Self::Context { Sha1Ctx { inner: Sha::new(ShaMode::Sha1) } }
    fn update(ctx: &mut Self::Context, data: &[u8]) { let _ = ctx.inner.update(data); }
    fn finalize(ctx: Self::Context, out: &mut [u8; 20]) { let _ = ctx.inner.finish(out); }
}
hasard_crypto::sha1_impl!(Sha1Driver);

#[derive(Clone, Copy)]
pub struct Sha224Ctx { inner: Sha }
struct Sha224Driver;
impl Sha224 for Sha224Driver {
    type Context = Sha224Ctx;
    fn init() -> Self::Context { Sha224Ctx { inner: Sha::new(ShaMode::Sha224) } }
    fn update(ctx: &mut Self::Context, data: &[u8]) { let _ = ctx.inner.update(data); }
    fn finalize(ctx: Self::Context, out: &mut [u8; 28]) { let _ = ctx.inner.finish(out); }
}
hasard_crypto::sha224_impl!(Sha224Driver);

fn inc32(j0: &[u8; 16]) -> [u8; 16] {
    let mut out = *j0;
    let mut c: u32 = 1;
    for i in (12..16).rev() {
        let v = out[i] as u32 + c;
        out[i] = v as u8; c = v >> 8;
        if c == 0 { break; }
    }
    out
}

fn ghash_buf(h: &[u8;16], aad: &[u8], ct: &[u8], out: &mut [u8;16]) -> Result<(), Error> {
    if aad.len() % 16 != 0 || ct.len() % 16 != 0 { return Err(Error::InvalidInput); }
    let total = aad.len() + ct.len() + 16;
    if total > 512 { return Err(Error::InvalidInput); }
    let mut buf = [0u8; 512];
    buf[..aad.len()].copy_from_slice(aad);
    buf[aad.len()..aad.len()+ct.len()].copy_from_slice(ct);
    let aad_bits = (aad.len() as u64) * 8;
    let ct_bits = (ct.len() as u64) * 8;
    let off = aad.len() + ct.len();
    buf[off..off+8].copy_from_slice(&aad_bits.to_be_bytes());
    buf[off+8..off+16].copy_from_slice(&ct_bits.to_be_bytes());
    let mut g = HwGmac::new();
    g.gmac(h, &buf[..off+16], out).map_err(map_gmac)
}

#[derive(Clone, Copy)]
pub struct Aes128GcmCtx { key: [u8; 16] }
struct Aes128GcmDriver;
impl Aes128Gcm for Aes128GcmDriver {
    type Context = Aes128GcmCtx;
    fn init(key: &[u8; 16]) -> Self::Context { Aes128GcmCtx { key: *key } }

    fn encrypt(ctx: &Self::Context, nonce: &[u8; 12], aad: &[u8], mut buffer: InOutBuf<'_, '_, u8>, tag: &mut [u8; 16]) -> Result<(), Error> {
        let len = buffer.len();
        if len % 16 != 0 || aad.len() % 16 != 0 { return Err(Error::InvalidInput); }
        // copy input -> output when not in place
        if !buffer.is_in_place() {
            buffer.get_out().copy_from_slice(buffer.get_in());
        }
        let mut aes = HwAes::new();
        let mut h=[0u8;16];
        aes.set_key(&ctx.key, KeyBits::K128, Mode::Ecb).map_err(map_aes)?;
        aes.encrypt(&[0u8;16], &mut h, None).map_err(map_aes)?;
        let mut j0=[0u8;16]; j0[..12].copy_from_slice(nonce); j0[15]=1;
        let mut ej0=[0u8;16];
        aes.set_key(&ctx.key, KeyBits::K128, Mode::Ecb).map_err(map_aes)?;
        aes.encrypt(&j0, &mut ej0, None).map_err(map_aes)?;
        let j1 = inc32(&j0);
        aes.set_key(&ctx.key, KeyBits::K128, Mode::Ctr).map_err(map_aes)?;
        let outp = buffer.get_out();
        let n = outp.len();
        let ptr = outp.as_mut_ptr();
        let slice = unsafe { core::slice::from_raw_parts_mut(ptr, n) };
        let in_slice = unsafe { core::slice::from_raw_parts(ptr as *const u8, n) };
        aes.encrypt(in_slice, slice, Some(&j1)).map_err(map_aes)?;
        let mut ghash=[0u8;16];
        ghash_buf(&h, aad, slice, &mut ghash)?;
        for i in 0..16 { tag[i]=ghash[i]^ej0[i]; }
        Ok(())
    }

    fn decrypt(ctx: &Self::Context, nonce: &[u8; 12], aad: &[u8], mut buffer: InOutBuf<'_, '_, u8>, tag: &[u8; 16]) -> Result<(), Error> {
        let len = buffer.len();
        if len % 16 != 0 || aad.len() % 16 != 0 { return Err(Error::InvalidInput); }
        let mut aes = HwAes::new();
        let mut h=[0u8;16];
        aes.set_key(&ctx.key, KeyBits::K128, Mode::Ecb).map_err(map_aes)?;
        aes.encrypt(&[0u8;16], &mut h, None).map_err(map_aes)?;
        let mut j0=[0u8;16]; j0[..12].copy_from_slice(nonce); j0[15]=1;
        let mut ej0=[0u8;16];
        aes.set_key(&ctx.key, KeyBits::K128, Mode::Ecb).map_err(map_aes)?;
        aes.encrypt(&j0, &mut ej0, None).map_err(map_aes)?;

        // verify tag over ciphertext (input)
        let mut ghash=[0u8;16];
        {
            let ct = buffer.get_in();
            ghash_buf(&h, aad, ct, &mut ghash)?;
        }
        let mut expected=[0u8;16];
        for i in 0..16 { expected[i]=ghash[i]^ej0[i]; }
        let mut diff: u8 = 0; for i in 0..16 { diff |= expected[i]^tag[i]; }
        if diff != 0 { return Err(Error::InvalidSignature); }

        if !buffer.is_in_place() {
            buffer.get_out().copy_from_slice(buffer.get_in());
        }
        let j1 = inc32(&j0);
        aes.set_key(&ctx.key, KeyBits::K128, Mode::Ctr).map_err(map_aes)?;
        let outp = buffer.get_out();
        let n = outp.len();
        let ptr = outp.as_mut_ptr();
        let slice = unsafe { core::slice::from_raw_parts_mut(ptr, n) };
        let in_slice = unsafe { core::slice::from_raw_parts(ptr as *const u8, n) };
        aes.decrypt(in_slice, slice, Some(&j1)).map_err(map_aes)?;
        Ok(())
    }
}
hasard_crypto::aes128_gcm_impl!(Aes128GcmDriver);

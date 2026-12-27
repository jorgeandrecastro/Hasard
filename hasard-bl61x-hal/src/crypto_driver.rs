//! `hasard-crypto` driver registrations for BL616 SEC_ENG (AES-GCM).
//! SHA drivers are registered in `sha.rs` (feature `crypto`).

use hasard_crypto::driver::{Aes128Gcm, Aes256Gcm, Aes128Ecb, Aes256Ecb, Aes128Cbc, Aes256Cbc, Aes128Ctr, Aes256Ctr, Error, InOutBuf};
use crate::aes::{Aes as HwAes, KeyBits, Mode};
use crate::gmac::Gmac as HwGmac;

fn map_aes(_: crate::aes::Error) -> Error { Error::HardwareError }
fn map_gmac(_: crate::gmac::Error) -> Error { Error::HardwareError }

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
        if !buffer.is_in_place() {
            let n = buffer.len();
            let src = buffer.get_in().as_ptr();
            let dst = buffer.get_out().as_mut_ptr();
            unsafe { core::ptr::copy_nonoverlapping(src, dst, n); }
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
            let n = buffer.len();
            let src = buffer.get_in().as_ptr();
            let dst = buffer.get_out().as_mut_ptr();
            unsafe { core::ptr::copy_nonoverlapping(src, dst, n); }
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


#[derive(Clone, Copy)]
pub struct Aes256GcmCtx { key: [u8; 32] }
struct Aes256GcmDriver;
impl Aes256Gcm for Aes256GcmDriver {
    type Context = Aes256GcmCtx;
    fn init(key: &[u8; 32]) -> Self::Context { Aes256GcmCtx { key: *key } }

    fn encrypt(ctx: &Self::Context, nonce: &[u8; 12], aad: &[u8], mut buffer: InOutBuf<'_, '_, u8>, tag: &mut [u8; 16]) -> Result<(), Error> {
        if buffer.len() % 16 != 0 || aad.len() % 16 != 0 { return Err(Error::InvalidInput); }
        if !buffer.is_in_place() {
            let n = buffer.len();
            let src = buffer.get_in().as_ptr();
            let dst = buffer.get_out().as_mut_ptr();
            unsafe { core::ptr::copy_nonoverlapping(src, dst, n); }
        }
        let mut aes = HwAes::new();
        let mut h=[0u8;16];
        aes.set_key(&ctx.key, KeyBits::K256, Mode::Ecb).map_err(map_aes)?;
        aes.encrypt(&[0u8;16], &mut h, None).map_err(map_aes)?;
        let mut j0=[0u8;16]; j0[..12].copy_from_slice(nonce); j0[15]=1;
        let mut ej0=[0u8;16];
        aes.set_key(&ctx.key, KeyBits::K256, Mode::Ecb).map_err(map_aes)?;
        aes.encrypt(&j0, &mut ej0, None).map_err(map_aes)?;
        let j1 = inc32(&j0);
        aes.set_key(&ctx.key, KeyBits::K256, Mode::Ctr).map_err(map_aes)?;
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
        if buffer.len() % 16 != 0 || aad.len() % 16 != 0 { return Err(Error::InvalidInput); }
        let mut aes = HwAes::new();
        let mut h=[0u8;16];
        aes.set_key(&ctx.key, KeyBits::K256, Mode::Ecb).map_err(map_aes)?;
        aes.encrypt(&[0u8;16], &mut h, None).map_err(map_aes)?;
        let mut j0=[0u8;16]; j0[..12].copy_from_slice(nonce); j0[15]=1;
        let mut ej0=[0u8;16];
        aes.set_key(&ctx.key, KeyBits::K256, Mode::Ecb).map_err(map_aes)?;
        aes.encrypt(&j0, &mut ej0, None).map_err(map_aes)?;
        let mut ghash=[0u8;16];
        { let ct = buffer.get_in(); ghash_buf(&h, aad, ct, &mut ghash)?; }
        let mut expected=[0u8;16];
        for i in 0..16 { expected[i]=ghash[i]^ej0[i]; }
        let mut diff: u8 = 0; for i in 0..16 { diff |= expected[i]^tag[i]; }
        if diff != 0 { return Err(Error::InvalidSignature); }
        if !buffer.is_in_place() {
            let n = buffer.len();
            let src = buffer.get_in().as_ptr();
            let dst = buffer.get_out().as_mut_ptr();
            unsafe { core::ptr::copy_nonoverlapping(src, dst, n); }
        }
        let j1 = inc32(&j0);
        aes.set_key(&ctx.key, KeyBits::K256, Mode::Ctr).map_err(map_aes)?;
        let outp = buffer.get_out();
        let n = outp.len();
        let ptr = outp.as_mut_ptr();
        let slice = unsafe { core::slice::from_raw_parts_mut(ptr, n) };
        let in_slice = unsafe { core::slice::from_raw_parts(ptr as *const u8, n) };
        aes.decrypt(in_slice, slice, Some(&j1)).map_err(map_aes)?;
        Ok(())
    }
}
hasard_crypto::aes256_gcm_impl!(Aes256GcmDriver);


fn check_blocks(buf: &InOutBuf<'_,'_,u8>) -> Result<(), Error> { if buf.len() % 16 != 0 { return Err(Error::InvalidInput); } Ok(()) }
fn copy_if_needed(buf: &mut InOutBuf<'_,'_,u8>) {
    if !buf.is_in_place() {
        let n = buf.len();
        let src = buf.get_in().as_ptr();
        let dst = buf.get_out().as_mut_ptr();
        unsafe { core::ptr::copy_nonoverlapping(src, dst, n); }
    }
}
fn out_slice(buf: &mut InOutBuf<'_,'_,u8>) -> &mut [u8] {
    let outp = buf.get_out(); let n=outp.len(); let ptr=outp.as_mut_ptr(); unsafe { core::slice::from_raw_parts_mut(ptr,n) }
}

#[derive(Clone, Copy)] pub struct Aes128EcbCtx { key:[u8;16] }
struct Aes128EcbDriver;
impl Aes128Ecb for Aes128EcbDriver {
    type Context = Aes128EcbCtx;
    fn init(key:&[u8;16])->Self::Context{Aes128EcbCtx{key:*key}}
    fn encrypt_blocks(ctx:&Self::Context, mut blocks: InOutBuf<'_,'_,u8>) { let _=check_blocks(&blocks); copy_if_needed(&mut blocks); let s=out_slice(&mut blocks); let mut aes=HwAes::new(); let _=aes.set_key(&ctx.key,KeyBits::K128,Mode::Ecb); let n=s.len(); let ptr=s.as_mut_ptr(); let a=unsafe{core::slice::from_raw_parts(ptr as *const u8,n)}; let b=unsafe{core::slice::from_raw_parts_mut(ptr,n)}; let _=aes.encrypt(a,b,None); }
    fn decrypt_blocks(ctx:&Self::Context, mut blocks: InOutBuf<'_,'_,u8>) { let _=check_blocks(&blocks); copy_if_needed(&mut blocks); let s=out_slice(&mut blocks); let mut aes=HwAes::new(); let _=aes.set_key(&ctx.key,KeyBits::K128,Mode::Ecb); let n=s.len(); let ptr=s.as_mut_ptr(); let a=unsafe{core::slice::from_raw_parts(ptr as *const u8,n)}; let b=unsafe{core::slice::from_raw_parts_mut(ptr,n)}; let _=aes.decrypt(a,b,None); }
}
hasard_crypto::aes128_ecb_impl!(Aes128EcbDriver);

#[derive(Clone, Copy)] pub struct Aes256EcbCtx { key:[u8;32] }
struct Aes256EcbDriver;
impl Aes256Ecb for Aes256EcbDriver {
    type Context = Aes256EcbCtx;
    fn init(key:&[u8;32])->Self::Context{Aes256EcbCtx{key:*key}}
    fn encrypt_blocks(ctx:&Self::Context, mut blocks: InOutBuf<'_,'_,u8>) { let _=check_blocks(&blocks); copy_if_needed(&mut blocks); let s=out_slice(&mut blocks); let mut aes=HwAes::new(); let _=aes.set_key(&ctx.key,KeyBits::K256,Mode::Ecb); let n=s.len(); let ptr=s.as_mut_ptr(); let a=unsafe{core::slice::from_raw_parts(ptr as *const u8,n)}; let b=unsafe{core::slice::from_raw_parts_mut(ptr,n)}; let _=aes.encrypt(a,b,None); }
    fn decrypt_blocks(ctx:&Self::Context, mut blocks: InOutBuf<'_,'_,u8>) { let _=check_blocks(&blocks); copy_if_needed(&mut blocks); let s=out_slice(&mut blocks); let mut aes=HwAes::new(); let _=aes.set_key(&ctx.key,KeyBits::K256,Mode::Ecb); let n=s.len(); let ptr=s.as_mut_ptr(); let a=unsafe{core::slice::from_raw_parts(ptr as *const u8,n)}; let b=unsafe{core::slice::from_raw_parts_mut(ptr,n)}; let _=aes.decrypt(a,b,None); }
}
hasard_crypto::aes256_ecb_impl!(Aes256EcbDriver);

#[derive(Clone, Copy)] pub struct Aes128CtrCtx { key:[u8;16], iv:[u8;16] }
struct Aes128CtrDriver;
impl Aes128Ctr for Aes128CtrDriver {
    type Context = Aes128CtrCtx;
    fn init(key:&[u8;16], iv:&[u8;16])->Self::Context{Aes128CtrCtx{key:*key, iv:*iv}}
    fn apply_keystream(ctx:&mut Self::Context, mut buf: InOutBuf<'_,'_,u8>) { if buf.len()%16!=0 { return; } copy_if_needed(&mut buf); let s=out_slice(&mut buf); let mut aes=HwAes::new(); let _=aes.set_key(&ctx.key,KeyBits::K128,Mode::Ctr); let n=s.len(); let ptr=s.as_mut_ptr(); let a=unsafe{core::slice::from_raw_parts(ptr as *const u8,n)}; let b=unsafe{core::slice::from_raw_parts_mut(ptr,n)}; let _=aes.encrypt(a,b,Some(&ctx.iv)); /* advance iv by blocks */ let blocks=(n/16) as u64; let mut ctr = u128::from_be_bytes(ctx.iv); ctr = ctr.wrapping_add(blocks as u128); ctx.iv = ctr.to_be_bytes()[0..16].try_into().unwrap(); }
}
hasard_crypto::aes128_ctr_impl!(Aes128CtrDriver);

#[derive(Clone, Copy)] pub struct Aes256CtrCtx { key:[u8;32], iv:[u8;16] }
struct Aes256CtrDriver;
impl Aes256Ctr for Aes256CtrDriver {
    type Context = Aes256CtrCtx;
    fn init(key:&[u8;32], iv:&[u8;16])->Self::Context{Aes256CtrCtx{key:*key, iv:*iv}}
    fn apply_keystream(ctx:&mut Self::Context, mut buf: InOutBuf<'_,'_,u8>) { if buf.len()%16!=0 { return; } copy_if_needed(&mut buf); let s=out_slice(&mut buf); let mut aes=HwAes::new(); let _=aes.set_key(&ctx.key,KeyBits::K256,Mode::Ctr); let n=s.len(); let ptr=s.as_mut_ptr(); let a=unsafe{core::slice::from_raw_parts(ptr as *const u8,n)}; let b=unsafe{core::slice::from_raw_parts_mut(ptr,n)}; let _=aes.encrypt(a,b,Some(&ctx.iv)); let blocks=(n/16) as u64; let mut ctr = u128::from_be_bytes(ctx.iv); ctr = ctr.wrapping_add(blocks as u128); ctx.iv = ctr.to_be_bytes()[0..16].try_into().unwrap(); }
}
hasard_crypto::aes256_ctr_impl!(Aes256CtrDriver);

#[derive(Clone, Copy)] pub struct Aes128CbcEncCtx { key:[u8;16], iv:[u8;16] }
#[derive(Clone, Copy)] pub struct Aes128CbcDecCtx { key:[u8;16], iv:[u8;16] }
struct Aes128CbcDriver;
impl Aes128Cbc for Aes128CbcDriver {
    type EncryptContext = Aes128CbcEncCtx; type DecryptContext = Aes128CbcDecCtx;
    fn encrypt_init(key:&[u8;16], iv:&[u8;16])->Self::EncryptContext{Aes128CbcEncCtx{key:*key,iv:*iv}}
    fn decrypt_init(key:&[u8;16], iv:&[u8;16])->Self::DecryptContext{Aes128CbcDecCtx{key:*key,iv:*iv}}
    fn encrypt_blocks(ctx:&mut Self::EncryptContext, mut blocks: InOutBuf<'_,'_,u8>) { if blocks.len()%16!=0 { return; } copy_if_needed(&mut blocks); let s=out_slice(&mut blocks); let mut aes=HwAes::new(); let _=aes.set_key(&ctx.key,KeyBits::K128,Mode::Cbc); let n=s.len(); let ptr=s.as_mut_ptr(); let a=unsafe{core::slice::from_raw_parts(ptr as *const u8,n)}; let b=unsafe{core::slice::from_raw_parts_mut(ptr,n)}; let _=aes.encrypt(a,b,Some(&ctx.iv)); if n>=16 { ctx.iv.copy_from_slice(&b[n-16..n]); } }
    fn decrypt_blocks(ctx:&mut Self::DecryptContext, mut blocks: InOutBuf<'_,'_,u8>) { if blocks.len()%16!=0 { return; } let n=blocks.len(); let mut next=[0u8;16]; { let inp=blocks.get_in(); if n>=16 { next.copy_from_slice(&inp[n-16..n]); } }
        copy_if_needed(&mut blocks); let s=out_slice(&mut blocks); let mut aes=HwAes::new(); let _=aes.set_key(&ctx.key,KeyBits::K128,Mode::Cbc); let ptr=s.as_mut_ptr(); let a=unsafe{core::slice::from_raw_parts(ptr as *const u8,n)}; let b=unsafe{core::slice::from_raw_parts_mut(ptr,n)}; let _=aes.decrypt(a,b,Some(&ctx.iv)); ctx.iv=next; }
}
hasard_crypto::aes128_cbc_impl!(Aes128CbcDriver);

#[derive(Clone, Copy)] pub struct Aes256CbcEncCtx { key:[u8;32], iv:[u8;16] }
#[derive(Clone, Copy)] pub struct Aes256CbcDecCtx { key:[u8;32], iv:[u8;16] }
struct Aes256CbcDriver;
impl Aes256Cbc for Aes256CbcDriver {
    type EncryptContext = Aes256CbcEncCtx; type DecryptContext = Aes256CbcDecCtx;
    fn encrypt_init(key:&[u8;32], iv:&[u8;16])->Self::EncryptContext{Aes256CbcEncCtx{key:*key,iv:*iv}}
    fn decrypt_init(key:&[u8;32], iv:&[u8;16])->Self::DecryptContext{Aes256CbcDecCtx{key:*key,iv:*iv}}
    fn encrypt_blocks(ctx:&mut Self::EncryptContext, mut blocks: InOutBuf<'_,'_,u8>) { if blocks.len()%16!=0 { return; } copy_if_needed(&mut blocks); let s=out_slice(&mut blocks); let mut aes=HwAes::new(); let _=aes.set_key(&ctx.key,KeyBits::K256,Mode::Cbc); let n=s.len(); let ptr=s.as_mut_ptr(); let a=unsafe{core::slice::from_raw_parts(ptr as *const u8,n)}; let b=unsafe{core::slice::from_raw_parts_mut(ptr,n)}; let _=aes.encrypt(a,b,Some(&ctx.iv)); if n>=16 { ctx.iv.copy_from_slice(&b[n-16..n]); } }
    fn decrypt_blocks(ctx:&mut Self::DecryptContext, mut blocks: InOutBuf<'_,'_,u8>) { if blocks.len()%16!=0 { return; } let n=blocks.len(); let mut next=[0u8;16]; { let inp=blocks.get_in(); if n>=16 { next.copy_from_slice(&inp[n-16..n]); } }
        copy_if_needed(&mut blocks); let s=out_slice(&mut blocks); let mut aes=HwAes::new(); let _=aes.set_key(&ctx.key,KeyBits::K256,Mode::Cbc); let ptr=s.as_mut_ptr(); let a=unsafe{core::slice::from_raw_parts(ptr as *const u8,n)}; let b=unsafe{core::slice::from_raw_parts_mut(ptr,n)}; let _=aes.decrypt(a,b,Some(&ctx.iv)); ctx.iv=next; }
}
hasard_crypto::aes256_cbc_impl!(Aes256CbcDriver);

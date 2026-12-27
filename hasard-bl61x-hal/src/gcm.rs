//! AES-GCM (AES-CTR + GMAC/GHASH) for BL616 SEC_ENG.
//!
//! Composition of [`aes::Aes`] and [`gmac::Gmac`]. Inputs must be 16-byte aligned (no partial blocks).

use crate::aes::{Aes, KeyBits, Mode as AesMode, Error as AesError};
use crate::gmac::{Gmac, Error as GmacError};

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Error {
    Aes(AesError),
    Gmac(GmacError),
    InvalidInput,
    AuthFailed,
}
impl From<AesError> for Error { fn from(e: AesError) -> Self { Error::Aes(e) } }
impl From<GmacError> for Error { fn from(e: GmacError) -> Self { Error::Gmac(e) } }

fn inc32(j0: &[u8; 16]) -> [u8; 16] {
    let mut out = *j0;
    let mut c: u32 = 1;
    for i in (12..16).rev() {
        let v = out[i] as u32 + c;
        out[i] = v as u8;
        c = v >> 8;
        if c == 0 { break; }
    }
    out
}

fn ghash(g: &mut Gmac, h: &[u8; 16], aad: &[u8], ct: &[u8], out: &mut [u8; 16]) -> Result<(), Error> {
    if aad.len() % 16 != 0 || ct.len() % 16 != 0 { return Err(Error::InvalidInput); }
    let aad_blocks = aad.len() / 16;
    let ct_blocks = ct.len() / 16;
    let total = (aad_blocks + ct_blocks + 1) * 16;
    // build buffer on stack in chunks? we need contiguous for gmac(); keep small by processing in one buffer when possible
    // For typical small messages, stack buffer is fine.
    let mut buf = [0u8; 256];
    if total > buf.len() { return Err(Error::InvalidInput); }
    let mut off = 0usize;
    buf[off..off + aad.len()].copy_from_slice(aad); off += aad.len();
    buf[off..off + ct.len()].copy_from_slice(ct); off += ct.len();
    // len block: aad_bits (64be) || ct_bits (64be)
    let aad_bits = (aad.len() as u64) * 8;
    let ct_bits = (ct.len() as u64) * 8;
    buf[off..off + 8].copy_from_slice(&0u64.to_be_bytes());
    // actually spec: 64-bit aad len then 64-bit ct len (both in bits)
    buf[off..off + 8].copy_from_slice(&aad_bits.to_be_bytes());
    buf[off + 8..off + 16].copy_from_slice(&ct_bits.to_be_bytes());
    off += 16;
    g.gmac(h, &buf[..off], out)?;
    Ok(())
}

/// AES-128/256-GCM encrypt. `iv` must be 12 bytes. `aad`/`pt`/`ct` must be 16-byte aligned. Writes tag.
pub fn encrypt(key: &[u8], bits: KeyBits, iv: &[u8; 12], aad: &[u8], pt: &[u8], ct: &mut [u8], tag: &mut [u8; 16]) -> Result<(), Error> {
    if pt.len() != ct.len() || pt.len() % 16 != 0 || aad.len() % 16 != 0 { return Err(Error::InvalidInput); }
    let mut aes = Aes::new();
    let mut h = [0u8; 16];
    aes.set_key(key, bits, AesMode::Ecb)?;
    aes.encrypt(&[0u8; 16], &mut h, None)?;

    let mut j0 = [0u8; 16];
    j0[..12].copy_from_slice(iv);
    j0[15] = 1;
    let mut ej0 = [0u8; 16];
    aes.set_key(key, bits, AesMode::Ecb)?;
    aes.encrypt(&j0, &mut ej0, None)?;

    let j1 = inc32(&j0);
    aes.set_key(key, bits, AesMode::Ctr)?;
    aes.encrypt(pt, ct, Some(&j1))?;

    let mut ghash_out = [0u8; 16];
    let mut g = Gmac::new();
    ghash(&mut g, &h, aad, ct, &mut ghash_out)?;
    for i in 0..16 { tag[i] = ghash_out[i] ^ ej0[i]; }
    Ok(())
}

/// AES-128/256-GCM decrypt/verify. Returns `AuthFailed` on tag mismatch.
pub fn decrypt(key: &[u8], bits: KeyBits, iv: &[u8; 12], aad: &[u8], ct: &[u8], pt: &mut [u8], tag: &[u8; 16]) -> Result<(), Error> {
    if pt.len() != ct.len() || ct.len() % 16 != 0 || aad.len() % 16 != 0 { return Err(Error::InvalidInput); }
    let mut aes = Aes::new();
    let mut h = [0u8; 16];
    aes.set_key(key, bits, AesMode::Ecb)?;
    aes.encrypt(&[0u8; 16], &mut h, None)?;

    let mut j0 = [0u8; 16];
    j0[..12].copy_from_slice(iv);
    j0[15] = 1;
    let mut ej0 = [0u8; 16];
    aes.set_key(key, bits, AesMode::Ecb)?;
    aes.encrypt(&j0, &mut ej0, None)?;

    let mut ghash_out = [0u8; 16];
    let mut g = Gmac::new();
    ghash(&mut g, &h, aad, ct, &mut ghash_out)?;
    let mut expected = [0u8; 16];
    for i in 0..16 { expected[i] = ghash_out[i] ^ ej0[i]; }
    // constant-time compare
    let mut diff: u8 = 0;
    for i in 0..16 { diff |= expected[i] ^ tag[i]; }
    if diff != 0 { return Err(Error::AuthFailed); }

    let j1 = inc32(&j0);
    aes.set_key(key, bits, AesMode::Ctr)?;
    aes.decrypt(ct, pt, Some(&j1))?;
    Ok(())
}

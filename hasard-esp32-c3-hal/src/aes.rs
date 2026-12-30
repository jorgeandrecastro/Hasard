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

fn write_text_in(src: &[u8; 16]) {
    let r = regs();
    let words = [
        u32::from_le_bytes(src[0..4].try_into().unwrap()),
        u32::from_le_bytes(src[4..8].try_into().unwrap()),
        u32::from_le_bytes(src[8..12].try_into().unwrap()),
        u32::from_le_bytes(src[12..16].try_into().unwrap()),
    ];
    unsafe {
        r.text_in_0().write(|w| w.bits(words[0]));
        r.text_in_1().write(|w| w.bits(words[1]));
        r.text_in_2().write(|w| w.bits(words[2]));
        r.text_in_3().write(|w| w.bits(words[3]));
    }
}

fn read_text_out(dst: &mut [u8; 16]) {
    let r = regs();
    let ws = [
        r.text_out_0().read().bits(),
        r.text_out_1().read().bits(),
        r.text_out_2().read().bits(),
        r.text_out_3().read().bits(),
    ];
    for (i, w) in ws.into_iter().enumerate() {
        dst[i * 4..i * 4 + 4].copy_from_slice(&w.to_le_bytes());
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
    let mut words = [0u32; 8];
    for (i, chunk) in key.chunks(4).enumerate() {
        let mut b = [0u8; 4];
        b.copy_from_slice(chunk);
        words[i] = u32::from_le_bytes(b);
    }
    unsafe {
        r.key_0().write(|w| w.bits(words[0]));
        r.key_1().write(|w| w.bits(words[1]));
        r.key_2().write(|w| w.bits(words[2]));
        r.key_3().write(|w| w.bits(words[3]));
        r.key_4().write(|w| w.bits(words[4]));
        r.key_5().write(|w| w.bits(words[5]));
        r.key_6().write(|w| w.bits(words[6]));
        r.key_7().write(|w| w.bits(words[7]));
    }
    write_text_in(block);
    r.trigger().write(|w| w.trigger().set_bit());
    while r.state().read().bits() != 0 {}
    read_text_out(block);
    Ok(())
}

fn encrypt_block_raw(block: &mut [u8; 16], key: &[u8]) {
    let mode = match key.len() {
        16 => 0,
        32 => 2,
        24 => 1,
        _ => return,
    };
    let _ = process(block, key, mode);
}
fn decrypt_block_raw(block: &mut [u8; 16], key: &[u8]) {
    let mode = match key.len() {
        16 => 4,
        32 => 6,
        24 => 5,
        _ => return,
    };
    let _ = process(block, key, mode);
}

fn xor_block(dst: &mut [u8; 16], src: &[u8; 16]) {
    for i in 0..16 {
        dst[i] ^= src[i];
    }
}

#[allow(dead_code)]
fn inc32(block: &mut [u8; 16]) {
    for i in (12..16).rev() {
        let (v, c) = block[i].overflowing_add(1);
        block[i] = v;
        if !c {
            break;
        }
    }
}

#[allow(dead_code)]
fn ghash_mul(x: &mut [u8; 16], h: &[u8; 16]) {
    let mut z = [0u8; 16];
    let mut v = *h;
    for i in 0..128 {
        let byte = i / 8;
        let bit = 7 - (i % 8);
        if (x[byte] >> bit) & 1 == 1 {
            for j in 0..16 {
                z[j] ^= v[j];
            }
        }
        let lsb = v[15] & 1;
        // right shift by 1
        for j in (1..16).rev() {
            v[j] = (v[j] >> 1) | (v[j - 1] << 7);
        }
        v[0] >>= 1;
        if lsb == 1 {
            v[0] ^= 0xe1;
        }
    }
    *x = z;
}

#[allow(dead_code)]
fn ghash(h: &[u8; 16], aad: &[u8], ct: &[u8]) -> [u8; 16] {
    let mut y = [0u8; 16];
    // AAD
    let mut i = 0;
    while i < aad.len() {
        let mut block = [0u8; 16];
        let n = core::cmp::min(16, aad.len() - i);
        block[..n].copy_from_slice(&aad[i..i + n]);
        for j in 0..16 {
            y[j] ^= block[j];
        }
        ghash_mul(&mut y, h);
        i += 16;
    }
    // ciphertext
    i = 0;
    while i < ct.len() {
        let mut block = [0u8; 16];
        let n = core::cmp::min(16, ct.len() - i);
        block[..n].copy_from_slice(&ct[i..i + n]);
        for j in 0..16 {
            y[j] ^= block[j];
        }
        ghash_mul(&mut y, h);
        i += 16;
    }
    // lengths
    let mut len_block = [0u8; 16];
    let aad_bits = (aad.len() as u64) * 8;
    let ct_bits = (ct.len() as u64) * 8;
    len_block[0..8].copy_from_slice(&aad_bits.to_be_bytes());
    len_block[8..16].copy_from_slice(&ct_bits.to_be_bytes());
    for j in 0..16 {
        y[j] ^= len_block[j];
    }
    ghash_mul(&mut y, h);
    y
}

#[allow(dead_code)]
fn ctr_crypt(key: &[u8], mut counter: [u8; 16], data: &mut [u8]) {
    let mut i = 0;
    while i < data.len() {
        let mut ks = counter;
        encrypt_block_raw(&mut ks, key);
        let n = core::cmp::min(16, data.len() - i);
        for j in 0..n {
            data[i + j] ^= ks[j];
        }
        inc32(&mut counter);
        i += n;
    }
}

#[allow(dead_code)]
fn gcm_encrypt(key: &[u8], nonce: &[u8; 12], aad: &[u8], buf: &mut [u8], tag: &mut [u8; 16]) {
    let mut h = [0u8; 16];
    encrypt_block_raw(&mut h, key);
    let mut j0 = [0u8; 16];
    j0[..12].copy_from_slice(nonce);
    j0[15] = 1;
    let mut j1 = j0;
    inc32(&mut j1);
    ctr_crypt(key, j1, buf);
    let s = ghash(&h, aad, buf);
    let mut t = j0;
    encrypt_block_raw(&mut t, key);
    for i in 0..16 {
        tag[i] = t[i] ^ s[i];
    }
}

#[allow(dead_code)]
fn gcm_decrypt(key: &[u8], nonce: &[u8; 12], aad: &[u8], buf: &mut [u8], tag: &[u8; 16]) -> bool {
    let mut h = [0u8; 16];
    encrypt_block_raw(&mut h, key);
    let mut j0 = [0u8; 16];
    j0[..12].copy_from_slice(nonce);
    j0[15] = 1;
    let s = ghash(&h, aad, buf);
    let mut t = j0;
    encrypt_block_raw(&mut t, key);
    let mut expected = [0u8; 16];
    for i in 0..16 {
        expected[i] = t[i] ^ s[i];
    }
    // constant-time compare
    let mut diff: u8 = 0;
    for i in 0..16 {
        diff |= expected[i] ^ tag[i];
    }
    if diff != 0 {
        return false;
    }
    let mut j1 = j0;
    inc32(&mut j1);
    ctr_crypt(key, j1, buf);
    true
}

#[allow(dead_code)]
fn ccm_encrypt(key: &[u8], nonce: &[u8], aad: &[u8], buf: &mut [u8], tag: &mut [u8]) -> Result<(), ()> {
    let tlen = tag.len();
    let nlen = nonce.len();
    if !(4..=14).contains(&tlen) || tlen % 2 != 0 {
        return Err(());
    }
    if !(7..=13).contains(&nlen) {
        return Err(());
    }
    let q = 15 - nlen;
    // B_0
    let mut b = [0u8; 16];
    let flags = ((if aad.is_empty() { 0u8 } else { 1u8 }) << 6) | (((tlen as u8 - 2) / 2) << 3) | ((q as u8) - 1);
    b[0] = flags;
    b[1..1 + nlen].copy_from_slice(nonce);
    let mlen = buf.len();
    // length in q bytes big-endian
    let mut m = mlen;
    for i in 0..q {
        b[15 - i] = (m & 0xff) as u8;
        m >>= 8;
    }
    if m != 0 {
        return Err(());
    } // message too long for q
    let mut x = b;
    encrypt_block_raw(&mut x, key);
    // AAD
    if !aad.is_empty() {
        let mut aad_block = [0u8; 16];
        let alen = aad.len();
        if alen >= 0xff00 {
            return Err(());
        }
        aad_block[0] = ((alen >> 8) & 0xff) as u8;
        aad_block[1] = (alen & 0xff) as u8;
        let mut off = 2usize;
        let mut ai = 0;
        while ai < alen {
            let n = core::cmp::min(16 - off, alen - ai);
            aad_block[off..off + n].copy_from_slice(&aad[ai..ai + n]);
            ai += n;
            off += n;
            if off == 16 || ai == alen {
                for j in 0..16 {
                    x[j] ^= aad_block[j];
                }
                encrypt_block_raw(&mut x, key);
                aad_block = [0u8; 16];
                off = 0;
            }
        }
    }
    // message blocks for tag
    let mut i = 0;
    while i < buf.len() {
        let mut block = [0u8; 16];
        let n = core::cmp::min(16, buf.len() - i);
        block[..n].copy_from_slice(&buf[i..i + n]);
        for j in 0..16 {
            x[j] ^= block[j];
        }
        encrypt_block_raw(&mut x, key);
        i += 16;
    }
    // A_i counter blocks
    let mut a0 = [0u8; 16];
    a0[0] = (q as u8) - 1;
    a0[1..1 + nlen].copy_from_slice(nonce);
    // S_0 for tag
    let mut s0 = a0;
    encrypt_block_raw(&mut s0, key);
    for j in 0..tlen {
        tag[j] = x[j] ^ s0[j];
    }
    // encrypt payload
    let mut ctr = 1u32;
    let mut p = 0;
    while p < buf.len() {
        let mut ai = a0;
        // set counter
        let mut c = ctr;
        for k in 0..q {
            ai[15 - k] = (c & 0xff) as u8;
            c >>= 8;
        }
        encrypt_block_raw(&mut ai, key);
        let n = core::cmp::min(16, buf.len() - p);
        for j in 0..n {
            buf[p + j] ^= ai[j];
        }
        p += 16;
        ctr += 1;
    }
    Ok(())
}

#[allow(dead_code)]
fn ccm_decrypt(key: &[u8], nonce: &[u8], aad: &[u8], buf: &mut [u8], tag: &[u8]) -> Result<(), ()> {
    // decrypt then recompute tag
    let tlen = tag.len();
    let nlen = nonce.len();
    if !(4..=14).contains(&tlen) || tlen % 2 != 0 {
        return Err(());
    }
    if !(7..=13).contains(&nlen) {
        return Err(());
    }
    let q = 15 - nlen;
    // decrypt payload
    let mut a0 = [0u8; 16];
    a0[0] = (q as u8) - 1;
    a0[1..1 + nlen].copy_from_slice(nonce);
    let mut ctr = 1u32;
    let mut p = 0;
    while p < buf.len() {
        let mut ai = a0;
        let mut c = ctr;
        for k in 0..q {
            ai[15 - k] = (c & 0xff) as u8;
            c >>= 8;
        }
        encrypt_block_raw(&mut ai, key);
        let n = core::cmp::min(16, buf.len() - p);
        for j in 0..n {
            buf[p + j] ^= ai[j];
        }
        p += 16;
        ctr += 1;
    }
    // compute tag over plaintext
    let mut expected = [0u8; 16];
    // reuse encrypt tag computation on plaintext in buf
    // build tag manually
    let mut b = [0u8; 16];
    let flags = ((if aad.is_empty() { 0u8 } else { 1u8 }) << 6) | (((tlen as u8 - 2) / 2) << 3) | ((q as u8) - 1);
    b[0] = flags;
    b[1..1 + nlen].copy_from_slice(nonce);
    let mlen = buf.len();
    let mut m = mlen;
    for i in 0..q {
        b[15 - i] = (m & 0xff) as u8;
        m >>= 8;
    }
    let mut x = b;
    encrypt_block_raw(&mut x, key);
    if !aad.is_empty() {
        let mut aad_block = [0u8; 16];
        let alen = aad.len();
        if alen >= 0xff00 {
            return Err(());
        }
        aad_block[0] = ((alen >> 8) & 0xff) as u8;
        aad_block[1] = (alen & 0xff) as u8;
        let mut off = 2usize;
        let mut ai2 = 0;
        while ai2 < alen {
            let n = core::cmp::min(16 - off, alen - ai2);
            aad_block[off..off + n].copy_from_slice(&aad[ai2..ai2 + n]);
            ai2 += n;
            off += n;
            if off == 16 || ai2 == alen {
                for j in 0..16 {
                    x[j] ^= aad_block[j];
                }
                encrypt_block_raw(&mut x, key);
                aad_block = [0u8; 16];
                off = 0;
            }
        }
    }
    let mut i = 0;
    while i < buf.len() {
        let mut block = [0u8; 16];
        let n = core::cmp::min(16, buf.len() - i);
        block[..n].copy_from_slice(&buf[i..i + n]);
        for j in 0..16 {
            x[j] ^= block[j];
        }
        encrypt_block_raw(&mut x, key);
        i += 16;
    }
    let mut s0 = a0;
    encrypt_block_raw(&mut s0, key);
    for j in 0..tlen {
        expected[j] = x[j] ^ s0[j];
    }
    let mut diff: u8 = 0;
    for j in 0..tlen {
        diff |= expected[j] ^ tag[j];
    }
    if diff == 0 { Ok(()) } else { Err(()) }
}

fn left_shift_onebit(src: &[u8; 16], dst: &mut [u8; 16]) -> u8 {
    let mut overflow = 0u8;
    for i in (0..16).rev() {
        dst[i] = (src[i] << 1) | overflow;
        overflow = (src[i] & 0x80) >> 7;
    }
    overflow
}

fn cmac_subkeys(key: &[u8]) -> ([u8; 16], [u8; 16]) {
    let mut l = [0u8; 16];
    encrypt_block_raw(&mut l, key);
    let mut k1 = [0u8; 16];
    let mut carry = left_shift_onebit(&l, &mut k1);
    if carry != 0 {
        k1[15] ^= 0x87;
    }
    let mut k2 = [0u8; 16];
    carry = left_shift_onebit(&k1, &mut k2);
    if carry != 0 {
        k2[15] ^= 0x87;
    }
    (k1, k2)
}

#[derive(Clone)]
pub struct AesCmac {
    key: [u8; 32],
    key_len: usize,
    k1: [u8; 16],
    k2: [u8; 16],
    buf: [u8; 16],
    buflen: usize,
    x: [u8; 16],
}

impl AesCmac {
    pub fn new_128(key: &[u8; 16]) -> Self {
        let (k1, k2) = cmac_subkeys(key);
        let mut k = [0u8; 32];
        k[..16].copy_from_slice(key);
        Self {
            key: k,
            key_len: 16,
            k1,
            k2,
            buf: [0; 16],
            buflen: 0,
            x: [0; 16],
        }
    }
    pub fn new_256(key: &[u8; 32]) -> Self {
        let (k1, k2) = cmac_subkeys(key);
        Self {
            key: *key,
            key_len: 32,
            k1,
            k2,
            buf: [0; 16],
            buflen: 0,
            x: [0; 16],
        }
    }
    fn key_bytes(&self) -> [u8; 32] {
        self.key
    }
    pub fn reset(&mut self) {
        self.buf = [0; 16];
        self.buflen = 0;
        self.x = [0; 16];
    }
    pub fn update(&mut self, mut data: &[u8]) {
        if data.is_empty() {
            return;
        }
        if self.buflen > 0 {
            let need = 16 - self.buflen;
            if data.len() <= need {
                self.buf[self.buflen..self.buflen + data.len()].copy_from_slice(data);
                self.buflen += data.len();
                return;
            }
            self.buf[self.buflen..].copy_from_slice(&data[..need]);
            for i in 0..16 {
                self.x[i] ^= self.buf[i];
            }
            let k = self.key_bytes();
            encrypt_block_raw(&mut self.x, &k[..self.key_len]);
            self.buflen = 0;
            data = &data[need..];
        }
        while data.len() > 16 {
            let mut block = [0u8; 16];
            block.copy_from_slice(&data[..16]);
            for i in 0..16 {
                self.x[i] ^= block[i];
            }
            let k = self.key_bytes();
            encrypt_block_raw(&mut self.x, &k[..self.key_len]);
            data = &data[16..];
        }
        if !data.is_empty() {
            self.buf[..data.len()].copy_from_slice(data);
            self.buflen = data.len();
        }
    }
    pub fn finalize(mut self, out: &mut [u8; 16]) {
        let mut last = [0u8; 16];
        if self.buflen == 16 {
            for i in 0..16 {
                last[i] = self.buf[i] ^ self.k1[i];
            }
        } else {
            last[..self.buflen].copy_from_slice(&self.buf[..self.buflen]);
            last[self.buflen] = 0x80;
            for i in 0..16 {
                last[i] ^= self.k2[i];
            }
        }
        for i in 0..16 {
            self.x[i] ^= last[i];
        }
        let k = self.key_bytes();
        encrypt_block_raw(&mut self.x, &k[..self.key_len]);
        *out = self.x;
    }
}

/// AES-128 ECB block cipher.
pub struct Aes128 {
    key: [u8; 16],
}

impl Aes128 {
    pub fn new(key: &[u8; 16]) -> Self {
        Self { key: *key }
    }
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
    pub fn new(key: &[u8; 32]) -> Self {
        Self { key: *key }
    }
    pub fn encrypt_block(&self, block: &mut [u8; 16]) {
        let _ = process(block, &self.key, 2);
    }
    pub fn decrypt_block(&self, block: &mut [u8; 16]) {
        let _ = process(block, &self.key, 6);
    }
}

/// AES-128 CBC.
#[derive(Clone)]
pub struct Aes128CbcEnc {
    key: [u8; 16],
    iv: [u8; 16],
}
impl Aes128CbcEnc {
    pub fn new(key: &[u8; 16], iv: &[u8; 16]) -> Self {
        Self { key: *key, iv: *iv }
    }
    pub fn encrypt_blocks(&mut self, blocks: &mut [u8]) {
        for chunk in blocks.chunks_exact_mut(16) {
            let b: &mut [u8; 16] = chunk.try_into().unwrap();
            xor_block(b, &self.iv);
            encrypt_block_raw(b, &self.key);
            self.iv = *b;
        }
    }
}
#[derive(Clone)]
pub struct Aes128CbcDec {
    key: [u8; 16],
    iv: [u8; 16],
}
impl Aes128CbcDec {
    pub fn new(key: &[u8; 16], iv: &[u8; 16]) -> Self {
        Self { key: *key, iv: *iv }
    }
    pub fn decrypt_blocks(&mut self, blocks: &mut [u8]) {
        for chunk in blocks.chunks_exact_mut(16) {
            let b: &mut [u8; 16] = chunk.try_into().unwrap();
            let next_iv = *b;
            decrypt_block_raw(b, &self.key);
            xor_block(b, &self.iv);
            self.iv = next_iv;
        }
    }
}

/// AES-256 CBC.
#[derive(Clone)]
pub struct Aes256CbcEnc {
    key: [u8; 32],
    iv: [u8; 16],
}
impl Aes256CbcEnc {
    pub fn new(key: &[u8; 32], iv: &[u8; 16]) -> Self {
        Self { key: *key, iv: *iv }
    }
    pub fn encrypt_blocks(&mut self, blocks: &mut [u8]) {
        for chunk in blocks.chunks_exact_mut(16) {
            let b: &mut [u8; 16] = chunk.try_into().unwrap();
            xor_block(b, &self.iv);
            encrypt_block_raw(b, &self.key);
            self.iv = *b;
        }
    }
}
#[derive(Clone)]
pub struct Aes256CbcDec {
    key: [u8; 32],
    iv: [u8; 16],
}
impl Aes256CbcDec {
    pub fn new(key: &[u8; 32], iv: &[u8; 16]) -> Self {
        Self { key: *key, iv: *iv }
    }
    pub fn decrypt_blocks(&mut self, blocks: &mut [u8]) {
        for chunk in blocks.chunks_exact_mut(16) {
            let b: &mut [u8; 16] = chunk.try_into().unwrap();
            let next_iv = *b;
            decrypt_block_raw(b, &self.key);
            xor_block(b, &self.iv);
            self.iv = next_iv;
        }
    }
}

/// AES-128 CTR (big-endian counter increment on full 128-bit block).
#[derive(Clone)]
pub struct Aes128Ctr {
    key: [u8; 16],
    counter: [u8; 16],
    keystream: [u8; 16],
    pos: usize,
}
impl Aes128Ctr {
    pub fn new(key: &[u8; 16], iv: &[u8; 16]) -> Self {
        Self {
            key: *key,
            counter: *iv,
            keystream: [0; 16],
            pos: 16,
        }
    }
    pub fn apply_keystream(&mut self, buf: &mut [u8]) {
        for b in buf.iter_mut() {
            if self.pos >= 16 {
                let mut block = self.counter;
                encrypt_block_raw(&mut block, &self.key);
                self.keystream = block;
                self.pos = 0;
                // increment counter (big-endian)
                for i in (0..16).rev() {
                    let (v, c) = self.counter[i].overflowing_add(1);
                    self.counter[i] = v;
                    if !c {
                        break;
                    }
                }
            }
            *b ^= self.keystream[self.pos];
            self.pos += 1;
        }
    }
}

/// AES-256 CTR.
#[derive(Clone)]
pub struct Aes256Ctr {
    key: [u8; 32],
    counter: [u8; 16],
    keystream: [u8; 16],
    pos: usize,
}
impl Aes256Ctr {
    pub fn new(key: &[u8; 32], iv: &[u8; 16]) -> Self {
        Self {
            key: *key,
            counter: *iv,
            keystream: [0; 16],
            pos: 16,
        }
    }
    pub fn apply_keystream(&mut self, buf: &mut [u8]) {
        for b in buf.iter_mut() {
            if self.pos >= 16 {
                let mut block = self.counter;
                encrypt_block_raw(&mut block, &self.key);
                self.keystream = block;
                self.pos = 0;
                for i in (0..16).rev() {
                    let (v, c) = self.counter[i].overflowing_add(1);
                    self.counter[i] = v;
                    if !c {
                        break;
                    }
                }
            }
            *b ^= self.keystream[self.pos];
            self.pos += 1;
        }
    }
}

#[cfg(feature = "crypto")]
mod crypto_driver {
    use super::{Aes128, Aes128CbcDec, Aes128CbcEnc, Aes128Ctr, Aes256, Aes256CbcDec, Aes256CbcEnc, Aes256Ctr};
    use hasard_crypto::driver::InOutBuf;

    #[derive(Clone)]
    struct Aes128Ctx {
        key: [u8; 16],
    }
    struct Aes128Driver;
    impl hasard_crypto::driver::Aes128Ecb for Aes128Driver {
        type Context = Aes128Ctx;
        fn init(key: &[u8; 16]) -> Self::Context {
            Aes128Ctx { key: *key }
        }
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
    struct Aes256Ctx {
        key: [u8; 32],
    }
    struct Aes256Driver;
    impl hasard_crypto::driver::Aes256Ecb for Aes256Driver {
        type Context = Aes256Ctx;
        fn init(key: &[u8; 32]) -> Self::Context {
            Aes256Ctx { key: *key }
        }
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

    struct Aes128CbcDriver;
    impl hasard_crypto::driver::Aes128Cbc for Aes128CbcDriver {
        type EncryptContext = Aes128CbcEnc;
        type DecryptContext = Aes128CbcDec;
        fn encrypt_init(key: &[u8; 16], iv: &[u8; 16]) -> Self::EncryptContext {
            Aes128CbcEnc::new(key, iv)
        }
        fn decrypt_init(key: &[u8; 16], iv: &[u8; 16]) -> Self::DecryptContext {
            Aes128CbcDec::new(key, iv)
        }
        fn encrypt_blocks(ctx: &mut Self::EncryptContext, blocks: InOutBuf<'_, '_, u8>) {
            ctx.encrypt_blocks(blocks.into_out_with_copied_in());
        }
        fn decrypt_blocks(ctx: &mut Self::DecryptContext, blocks: InOutBuf<'_, '_, u8>) {
            ctx.decrypt_blocks(blocks.into_out_with_copied_in());
        }
    }
    hasard_crypto::aes128_cbc_impl!(Aes128CbcDriver);

    struct Aes256CbcDriver;
    impl hasard_crypto::driver::Aes256Cbc for Aes256CbcDriver {
        type EncryptContext = Aes256CbcEnc;
        type DecryptContext = Aes256CbcDec;
        fn encrypt_init(key: &[u8; 32], iv: &[u8; 16]) -> Self::EncryptContext {
            Aes256CbcEnc::new(key, iv)
        }
        fn decrypt_init(key: &[u8; 32], iv: &[u8; 16]) -> Self::DecryptContext {
            Aes256CbcDec::new(key, iv)
        }
        fn encrypt_blocks(ctx: &mut Self::EncryptContext, blocks: InOutBuf<'_, '_, u8>) {
            ctx.encrypt_blocks(blocks.into_out_with_copied_in());
        }
        fn decrypt_blocks(ctx: &mut Self::DecryptContext, blocks: InOutBuf<'_, '_, u8>) {
            ctx.decrypt_blocks(blocks.into_out_with_copied_in());
        }
    }
    hasard_crypto::aes256_cbc_impl!(Aes256CbcDriver);

    struct Aes128CtrDriver;
    impl hasard_crypto::driver::Aes128Ctr for Aes128CtrDriver {
        type Context = Aes128Ctr;
        fn init(key: &[u8; 16], iv: &[u8; 16]) -> Self::Context {
            Aes128Ctr::new(key, iv)
        }
        fn apply_keystream(ctx: &mut Self::Context, buf: InOutBuf<'_, '_, u8>) {
            ctx.apply_keystream(buf.into_out_with_copied_in());
        }
    }
    hasard_crypto::aes128_ctr_impl!(Aes128CtrDriver);

    struct Aes256CtrDriver;
    impl hasard_crypto::driver::Aes256Ctr for Aes256CtrDriver {
        type Context = Aes256Ctr;
        fn init(key: &[u8; 32], iv: &[u8; 16]) -> Self::Context {
            Aes256Ctr::new(key, iv)
        }
        fn apply_keystream(ctx: &mut Self::Context, buf: InOutBuf<'_, '_, u8>) {
            ctx.apply_keystream(buf.into_out_with_copied_in());
        }
    }
    hasard_crypto::aes256_ctr_impl!(Aes256CtrDriver);

    #[derive(Clone)]
    struct Aes128GcmCtx {
        key: [u8; 16],
    }
    struct Aes128GcmDriver;
    impl hasard_crypto::driver::Aes128Gcm for Aes128GcmDriver {
        type Context = Aes128GcmCtx;
        fn init(key: &[u8; 16]) -> Self::Context {
            Aes128GcmCtx { key: *key }
        }
        fn encrypt(
            ctx: &Self::Context,
            nonce: &[u8; 12],
            aad: &[u8],
            buffer: InOutBuf<'_, '_, u8>,
            tag: &mut [u8; 16],
        ) -> Result<(), hasard_crypto::Error> {
            super::gcm_encrypt(&ctx.key, nonce, aad, buffer.into_out_with_copied_in(), tag);
            Ok(())
        }
        fn decrypt(
            ctx: &Self::Context,
            nonce: &[u8; 12],
            aad: &[u8],
            buffer: InOutBuf<'_, '_, u8>,
            tag: &[u8; 16],
        ) -> Result<(), hasard_crypto::Error> {
            let out = buffer.into_out_with_copied_in();
            // copy ciphertext for auth check? gcm_decrypt checks tag over ciphertext (buf) then decrypts in place
            if super::gcm_decrypt(&ctx.key, nonce, aad, out, tag) {
                Ok(())
            } else {
                Err(hasard_crypto::Error::InvalidSignature)
            }
        }
    }
    hasard_crypto::aes128_gcm_impl!(Aes128GcmDriver);

    #[derive(Clone)]
    struct Aes256GcmCtx {
        key: [u8; 32],
    }
    struct Aes256GcmDriver;
    impl hasard_crypto::driver::Aes256Gcm for Aes256GcmDriver {
        type Context = Aes256GcmCtx;
        fn init(key: &[u8; 32]) -> Self::Context {
            Aes256GcmCtx { key: *key }
        }
        fn encrypt(
            ctx: &Self::Context,
            nonce: &[u8; 12],
            aad: &[u8],
            buffer: InOutBuf<'_, '_, u8>,
            tag: &mut [u8; 16],
        ) -> Result<(), hasard_crypto::Error> {
            super::gcm_encrypt(&ctx.key, nonce, aad, buffer.into_out_with_copied_in(), tag);
            Ok(())
        }
        fn decrypt(
            ctx: &Self::Context,
            nonce: &[u8; 12],
            aad: &[u8],
            buffer: InOutBuf<'_, '_, u8>,
            tag: &[u8; 16],
        ) -> Result<(), hasard_crypto::Error> {
            let out = buffer.into_out_with_copied_in();
            if super::gcm_decrypt(&ctx.key, nonce, aad, out, tag) {
                Ok(())
            } else {
                Err(hasard_crypto::Error::InvalidSignature)
            }
        }
    }
    hasard_crypto::aes256_gcm_impl!(Aes256GcmDriver);

    #[derive(Clone)]
    struct Aes128CcmCtx {
        key: [u8; 16],
    }
    struct Aes128CcmDriver;
    impl hasard_crypto::driver::Aes128Ccm for Aes128CcmDriver {
        type Context = Aes128CcmCtx;
        fn init(key: &[u8; 16]) -> Self::Context {
            Aes128CcmCtx { key: *key }
        }
        fn encrypt(
            ctx: &Self::Context,
            nonce: &[u8],
            aad: &[u8],
            buffer: InOutBuf<'_, '_, u8>,
            tag: &mut [u8],
        ) -> Result<(), hasard_crypto::Error> {
            super::ccm_encrypt(&ctx.key, nonce, aad, buffer.into_out_with_copied_in(), tag)
                .map_err(|_| hasard_crypto::Error::InvalidInput)
        }
        fn decrypt(
            ctx: &Self::Context,
            nonce: &[u8],
            aad: &[u8],
            buffer: InOutBuf<'_, '_, u8>,
            tag: &[u8],
        ) -> Result<(), hasard_crypto::Error> {
            super::ccm_decrypt(&ctx.key, nonce, aad, buffer.into_out_with_copied_in(), tag)
                .map_err(|_| hasard_crypto::Error::InvalidSignature)
        }
    }
    hasard_crypto::aes128_ccm_impl!(Aes128CcmDriver);

    #[derive(Clone)]
    struct Aes256CcmCtx {
        key: [u8; 32],
    }
    struct Aes256CcmDriver;
    impl hasard_crypto::driver::Aes256Ccm for Aes256CcmDriver {
        type Context = Aes256CcmCtx;
        fn init(key: &[u8; 32]) -> Self::Context {
            Aes256CcmCtx { key: *key }
        }
        fn encrypt(
            ctx: &Self::Context,
            nonce: &[u8],
            aad: &[u8],
            buffer: InOutBuf<'_, '_, u8>,
            tag: &mut [u8],
        ) -> Result<(), hasard_crypto::Error> {
            super::ccm_encrypt(&ctx.key, nonce, aad, buffer.into_out_with_copied_in(), tag)
                .map_err(|_| hasard_crypto::Error::InvalidInput)
        }
        fn decrypt(
            ctx: &Self::Context,
            nonce: &[u8],
            aad: &[u8],
            buffer: InOutBuf<'_, '_, u8>,
            tag: &[u8],
        ) -> Result<(), hasard_crypto::Error> {
            super::ccm_decrypt(&ctx.key, nonce, aad, buffer.into_out_with_copied_in(), tag)
                .map_err(|_| hasard_crypto::Error::InvalidSignature)
        }
    }
    hasard_crypto::aes256_ccm_impl!(Aes256CcmDriver);

    struct Aes128CmacDriver;
    impl hasard_crypto::driver::Aes128Cmac for Aes128CmacDriver {
        type Context = super::AesCmac;
        fn init(key: &[u8; 16]) -> Self::Context {
            super::AesCmac::new_128(key)
        }
        fn update(ctx: &mut Self::Context, data: &[u8]) {
            ctx.update(data);
        }
        fn finalize(ctx: Self::Context, out: &mut [u8; 16]) {
            ctx.finalize(out);
        }
        fn reset(ctx: &mut Self::Context) {
            ctx.reset();
        }
    }
    hasard_crypto::aes128_cmac_impl!(Aes128CmacDriver);

    struct Aes256CmacDriver;
    impl hasard_crypto::driver::Aes256Cmac for Aes256CmacDriver {
        type Context = super::AesCmac;
        fn init(key: &[u8; 32]) -> Self::Context {
            super::AesCmac::new_256(key)
        }
        fn update(ctx: &mut Self::Context, data: &[u8]) {
            ctx.update(data);
        }
        fn finalize(ctx: Self::Context, out: &mut [u8; 16]) {
            ctx.finalize(out);
        }
        fn reset(ctx: &mut Self::Context) {
            ctx.reset();
        }
    }
    hasard_crypto::aes256_cmac_impl!(Aes256CmacDriver);

    const _: () = {
        assert!(core::mem::size_of::<Aes128Ctx>() <= 384);
        assert!(core::mem::align_of::<Aes128Ctx>() <= 16);
        assert!(core::mem::size_of::<Aes256Ctx>() <= 384);
        assert!(core::mem::align_of::<Aes256Ctx>() <= 16);
        assert!(core::mem::size_of::<Aes128CbcEnc>() <= 400);
        assert!(core::mem::size_of::<Aes256CbcEnc>() <= 528);
        assert!(core::mem::size_of::<Aes128Ctr>() <= 432);
        assert!(core::mem::size_of::<Aes256Ctr>() <= 432);
        assert!(core::mem::size_of::<Aes128GcmCtx>() <= 450);
        assert!(core::mem::size_of::<Aes256GcmCtx>() <= 540);
        assert!(core::mem::size_of::<Aes128CcmCtx>() <= 512);
        assert!(core::mem::size_of::<Aes256CcmCtx>() <= 512);
        assert!(core::mem::size_of::<super::AesCmac>() <= 432);
        assert!(core::mem::align_of::<super::AesCmac>() <= 16);
    };
}

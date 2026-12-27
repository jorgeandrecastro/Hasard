//! SHA accelerator (SEC_ENG) for BL616.
//!
//! Blocking SHA-1/224/256/384/512(/512T) using SEC_ENG SHA engine. MMIO (PAC has no SEC_ENG peripheral).
//! Sequence follows Bouffalo SDK `bflb_sec_sha`.

use crate::pac;

/// SHA errors.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Error {
    /// SEC_ENG clock gate is not enabled.
    ClockDisabled,
    /// Engine busy did not clear before timeout.
    Timeout,
    /// Output buffer too small.
    BadLen,
}

const SEC_ENG_BASE: usize = pac::memory_map::SEC_ENG_BASE;

const SE_SHA_0_CTRL: usize = 0x00;
const SE_SHA_0_MSA: usize = 0x04;
const SE_SHA_0_HASH_L_0: usize = 0x10;
const SE_SHA_0_HASH_H_0: usize = 0x30;

const SHA_BUSY: u32 = 1 << 0;
const SHA_TRIG_1T: u32 = 1 << 1;
const SHA_MODE_SHIFT: u32 = 2;
const SHA_MODE_MASK: u32 = 0x7 << SHA_MODE_SHIFT;
const SHA_EN: u32 = 1 << 5;
const SHA_HASH_SEL: u32 = 1 << 6;
const SHA_MODE_EXT_SHIFT: u32 = 12;
const SHA_MODE_EXT_MASK: u32 = 0x3 << SHA_MODE_EXT_SHIFT;
const SHA_MSG_LEN_SHIFT: u32 = 16;
const SHA_MSG_LEN_MASK: u32 = 0xffff << SHA_MSG_LEN_SHIFT;

const TIMEOUT_SPINS: u32 = 4_000_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ShaMode {
    Sha256,
    Sha224,
    Sha1,
    Sha512,
    Sha384,
    Sha512t224,
    Sha512t256,
}
impl ShaMode {
    fn bits(self) -> u32 {
        match self {
            ShaMode::Sha256 => 0,
            ShaMode::Sha224 => 1,
            ShaMode::Sha1 => 2,
            ShaMode::Sha512 => 4,
            ShaMode::Sha384 => 5,
            ShaMode::Sha512t224 => 6,
            ShaMode::Sha512t256 => 7,
        }
    }
    fn block_len(self) -> usize { match self { ShaMode::Sha512 | ShaMode::Sha384 | ShaMode::Sha512t224 | ShaMode::Sha512t256 => 128, _ => 64 } }
    fn digest_len(self) -> usize {
        match self {
            ShaMode::Sha1 => 20,
            ShaMode::Sha224 | ShaMode::Sha512t224 => 28,
            ShaMode::Sha256 | ShaMode::Sha512t256 => 32,
            ShaMode::Sha384 => 48,
            ShaMode::Sha512 => 64,
        }
    }
    fn is_512(self) -> bool { self.block_len() == 128 }
}

#[inline(always)] fn reg(offset: usize) -> *mut u32 { (SEC_ENG_BASE + offset) as *mut u32 }
#[inline(always)] fn read_reg(offset: usize) -> u32 { unsafe { core::ptr::read_volatile(reg(offset)) } }
#[inline(always)] fn write_reg(offset: usize, val: u32) { unsafe { core::ptr::write_volatile(reg(offset), val) } }
#[inline(always)] fn rmw(offset: usize, f: impl FnOnce(u32) -> u32) { let v = read_reg(offset); write_reg(offset, f(v)); }

fn sec_eng_clock_enabled() -> bool {
    let glb = unsafe { &*pac::Glb::ptr() };
    glb.cgen_cfg1().read().cgen_s1_sec_eng().bit_is_set()
}
fn enable_sec_eng_clock() {
    let glb = unsafe { &*pac::Glb::ptr() };
    glb.cgen_cfg1().modify(|_, w| w.cgen_s1_sec_eng().set_bit());
}
fn nocache_addr(addr: u32) -> u32 { if (0x6200_0000..0x6400_0000).contains(&addr) { addr & !0x4000_0000 } else { addr } }

fn wait_not_busy() -> Result<(), Error> {
    let mut spins: u32 = 0;
    while read_reg(SE_SHA_0_CTRL) & SHA_BUSY != 0 {
        core::hint::spin_loop();
        spins = spins.wrapping_add(1);
        if spins > TIMEOUT_SPINS { return Err(Error::Timeout); }
    }
    Ok(())
}

#[repr(C, align(32))]
struct Aligned256([u8; 256]);
static mut SHA_STAGING: Aligned256 = Aligned256([0u8; 256]);
fn staging_nc() -> *mut u8 { nocache_addr(core::ptr::addr_of_mut!(SHA_STAGING) as u32) as *mut u8 }
fn stage_write(offset: usize, src: &[u8]) { unsafe { core::ptr::copy_nonoverlapping(src.as_ptr(), staging_nc().add(offset), src.len()); } }

fn trigger_blocks(msa: u32, blocks: u16, feed: bool, mode: u32) -> Result<(), Error> {
    wait_not_busy()?;
    write_reg(SE_SHA_0_MSA, msa);
    let mut v = read_reg(SE_SHA_0_CTRL);
    if feed { v |= SHA_HASH_SEL; } else { v &= !SHA_HASH_SEL; }
    v |= SHA_EN;
    v &= !(1 << 15);
    v &= !SHA_MODE_EXT_MASK;
    v &= !SHA_MODE_MASK;
    v |= mode << SHA_MODE_SHIFT;
    v &= !SHA_MSG_LEN_MASK;
    v |= ((blocks as u32) << SHA_MSG_LEN_SHIFT) & SHA_MSG_LEN_MASK;
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    write_reg(SE_SHA_0_CTRL, v);
    write_reg(SE_SHA_0_CTRL, v | SHA_TRIG_1T);
    wait_not_busy()?;
    Ok(())
}

/// Generic SHA context (SHA-1/224/256/384/512/512T).
#[derive(Clone, Copy)]
pub struct Sha {
    mode: ShaMode,
    total: [u64; 2],
    buf: [u8; 128],
    buf_len: usize,
    feed: bool,
}

impl Sha {
    pub fn new(mode: ShaMode) -> Self {
        enable_sec_eng_clock();
        rmw(SE_SHA_0_CTRL, |mut v| {
            v &= !SHA_MODE_EXT_MASK;
            v &= !SHA_MODE_MASK;
            v |= mode.bits() << SHA_MODE_SHIFT;
            v |= SHA_EN;
            v &= !SHA_HASH_SEL;
            v &= !(1 << 15);
            v
        });
        Self { mode, total: [0, 0], buf: [0; 128], buf_len: 0, feed: false }
    }

    fn feed_blocks(&mut self, data: &[u8], mut blocks: usize) -> Result<(), Error> {
        let bl = self.mode.block_len();
        let mut off = 0usize;
        let max = 256 / bl;
        while blocks > 0 {
            let chunk = core::cmp::min(blocks, max);
            let bytes = chunk * bl;
            stage_write(0, &data[off..off + bytes]);
            core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
            trigger_blocks(nocache_addr(core::ptr::addr_of!(SHA_STAGING) as u32), chunk as u16, self.feed, self.mode.bits())?;
            self.feed = true;
            off += bytes;
            blocks -= chunk;
        }
        Ok(())
    }

    pub fn update(&mut self, input: &[u8]) -> Result<(), Error> {
        if input.is_empty() { return Ok(()); }
        if !sec_eng_clock_enabled() { return Err(Error::ClockDisabled); }
        let bl = self.mode.block_len();
        let mut data = input;
        self.total[0] = self.total[0].wrapping_add(data.len() as u64);
        // (total[1] overflow not expected on embedded sizes)
        if self.buf_len > 0 {
            let need = bl - self.buf_len;
            if data.len() < need {
                self.buf[self.buf_len..self.buf_len + data.len()].copy_from_slice(data);
                self.buf_len += data.len();
                return Ok(());
            }
            self.buf[self.buf_len..bl].copy_from_slice(&data[..need]);
            stage_write(0, &self.buf[..bl]);
            core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
            trigger_blocks(nocache_addr(core::ptr::addr_of!(SHA_STAGING) as u32), 1, self.feed, self.mode.bits())?;
            self.feed = true;
            self.buf_len = 0;
            data = &data[need..];
        }
        let full_blocks = data.len() / bl;
        if full_blocks > 0 {
            self.feed_blocks(&data[..full_blocks * bl], full_blocks)?;
            data = &data[full_blocks * bl..];
        }
        if !data.is_empty() {
            self.buf[..data.len()].copy_from_slice(data);
            self.buf_len = data.len();
        }
        Ok(())
    }

    pub fn finish(mut self, out: &mut [u8]) -> Result<(), Error> {
        let bl = self.mode.block_len();
        let dl = self.mode.digest_len();
        if out.len() < dl { return Err(Error::BadLen); }
        let bit_len = self.total[0].wrapping_mul(8);
        let mut pad = [0u8; 256];
        let mut n = self.buf_len;
        pad[..n].copy_from_slice(&self.buf[..n]);
        pad[n] = 0x80; n += 1;
        // length field: 64-bit BE for SHA-1/224/256, 128-bit BE for SHA-512 family (high 64 zero here)
        let len_off = if self.mode.is_512() { 112 } else { 56 };
        let lo_off = if self.mode.is_512() { len_off + 8 } else { len_off }; // low 64 bits position
        if n > len_off {
            let total_pad = bl * 2;
            let lo = total_pad - 8;
            pad[lo] = (bit_len >> 56) as u8;
            pad[lo + 1] = (bit_len >> 48) as u8;
            pad[lo + 2] = (bit_len >> 40) as u8;
            pad[lo + 3] = (bit_len >> 32) as u8;
            pad[lo + 4] = (bit_len >> 24) as u8;
            pad[lo + 5] = (bit_len >> 16) as u8;
            pad[lo + 6] = (bit_len >> 8) as u8;
            pad[lo + 7] = bit_len as u8;
            self.feed_blocks(&pad[..total_pad], 2)?;
        } else {
            pad[lo_off] = (bit_len >> 56) as u8;
            pad[lo_off + 1] = (bit_len >> 48) as u8;
            pad[lo_off + 2] = (bit_len >> 40) as u8;
            pad[lo_off + 3] = (bit_len >> 32) as u8;
            pad[lo_off + 4] = (bit_len >> 24) as u8;
            pad[lo_off + 5] = (bit_len >> 16) as u8;
            pad[lo_off + 6] = (bit_len >> 8) as u8;
            pad[lo_off + 7] = bit_len as u8;
            self.feed_blocks(&pad[..bl], 1)?;
        }

        wait_not_busy()?;
        let mut p = 0usize;
        if self.mode.is_512() {
            // 64-bit words stored as H(i), L(i) pairs
            let pairs = (dl + 7) / 8;
            for i in 0..pairs {
                for off in [SE_SHA_0_HASH_H_0, SE_SHA_0_HASH_L_0] {
                    let word = read_reg(off + (i * 4));
                    let bytes = [ (word & 0xff) as u8, ((word>>8)&0xff) as u8, ((word>>16)&0xff) as u8, ((word>>24)&0xff) as u8 ];
                    let take = core::cmp::min(4, dl.saturating_sub(p));
                    if take == 0 { break; }
                    out[p..p+take].copy_from_slice(&bytes[..take]);
                    p += take;
                }
            }
        } else {
            let words = (dl + 3) / 4;
            for i in 0..words {
                let word = read_reg(SE_SHA_0_HASH_L_0 + (i * 4));
                let bytes = [ (word & 0xff) as u8, ((word>>8)&0xff) as u8, ((word>>16)&0xff) as u8, ((word>>24)&0xff) as u8 ];
                let take = core::cmp::min(4, dl - p);
                out[p..p+take].copy_from_slice(&bytes[..take]);
                p += take;
            }
        }
        rmw(SE_SHA_0_CTRL, |v| (v & !SHA_HASH_SEL) & !SHA_EN);
        Ok(())
    }

    pub fn digest(mode: ShaMode, input: &[u8], out: &mut [u8]) -> Result<(), Error> {
        let mut ctx = Self::new(mode);
        ctx.update(input)?;
        ctx.finish(out)
    }
}

/// SHA-256 convenience wrapper (backward compatible).
#[derive(Clone, Copy)]
pub struct Sha256 { inner: Sha }
impl Sha256 {
    pub fn new() -> Self { Self { inner: Sha::new(ShaMode::Sha256) } }
    pub fn update(&mut self, input: &[u8]) -> Result<(), Error> { self.inner.update(input) }
    pub fn finish(self, out: &mut [u8; 32]) -> Result<(), Error> { let mut t=[0u8;32]; self.inner.finish(&mut t)?; out.copy_from_slice(&t); Ok(()) }
    pub fn digest(input: &[u8], out: &mut [u8; 32]) -> Result<(), Error> { Sha::digest(ShaMode::Sha256, input, out) }
}
impl Default for Sha256 { fn default() -> Self { Self::new() } }

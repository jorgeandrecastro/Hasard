//! SHA accelerator (SEC_ENG) for BL616.
//!
//! Blocking SHA-256 using SEC_ENG SHA engine. MMIO (PAC has no SEC_ENG peripheral).
//! Sequence follows Bouffalo SDK `bflb_sec_sha`.

use crate::pac;

/// SHA errors.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Error {
    /// SEC_ENG clock gate is not enabled.
    ClockDisabled,
    /// Engine busy did not clear before timeout.
    Timeout,
}

const SEC_ENG_BASE: usize = pac::memory_map::SEC_ENG_BASE;

const SE_SHA_0_CTRL: usize = 0x00;
const SE_SHA_0_MSA: usize = 0x04;
const SE_SHA_0_HASH_L_0: usize = 0x10;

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

const SHA_MODE_SHA256: u32 = 0;
const TIMEOUT_SPINS: u32 = 4_000_000;

#[inline(always)]
fn reg(offset: usize) -> *mut u32 { (SEC_ENG_BASE + offset) as *mut u32 }
#[inline(always)]
fn read_reg(offset: usize) -> u32 { unsafe { core::ptr::read_volatile(reg(offset)) } }
#[inline(always)]
fn write_reg(offset: usize, val: u32) { unsafe { core::ptr::write_volatile(reg(offset), val) } }
#[inline(always)]
fn rmw(offset: usize, f: impl FnOnce(u32) -> u32) {
    let v = read_reg(offset);
    write_reg(offset, f(v));
}

fn sec_eng_clock_enabled() -> bool {
    let glb = unsafe { &*pac::Glb::ptr() };
    glb.cgen_cfg1().read().cgen_s1_sec_eng().bit_is_set()
}
fn enable_sec_eng_clock() {
    let glb = unsafe { &*pac::Glb::ptr() };
    glb.cgen_cfg1().modify(|_, w| w.cgen_s1_sec_eng().set_bit());
}

fn nocache_addr(addr: u32) -> u32 {
    if (0x6200_0000..0x6400_0000).contains(&addr) { addr & !0x4000_0000 } else { addr }
}

fn wait_not_busy() -> Result<(), Error> {
    let mut spins: u32 = 0;
    while read_reg(SE_SHA_0_CTRL) & SHA_BUSY != 0 {
        core::hint::spin_loop();
        spins = spins.wrapping_add(1);
        if spins > TIMEOUT_SPINS {
            return Err(Error::Timeout);
        }
    }
    Ok(())
}

#[repr(C, align(32))]
struct Aligned256([u8; 256]);

// Staging buffer written/read via non-cacheable alias to avoid cache aliasing with SEC_ENG DMA.
static mut SHA_STAGING: Aligned256 = Aligned256([0u8; 256]);

fn staging_nc() -> *mut u8 {
    let raw = core::ptr::addr_of_mut!(SHA_STAGING) as *mut u8;
    nocache_addr(raw as u32) as *mut u8
}

fn stage_write(offset: usize, src: &[u8]) {
    unsafe {
        let dst = staging_nc().add(offset);
        core::ptr::copy_nonoverlapping(src.as_ptr(), dst, src.len());
    }
}

fn stage_zero(offset: usize, len: usize) {
    unsafe {
        let dst = staging_nc().add(offset);
        core::ptr::write_bytes(dst, 0, len);
    }
}

fn trigger_blocks(msa: u32, blocks: u16, feed: bool) -> Result<(), Error> {
    wait_not_busy()?;
    write_reg(SE_SHA_0_MSA, msa);
    let mut v = read_reg(SE_SHA_0_CTRL);
    if feed { v |= SHA_HASH_SEL; } else { v &= !SHA_HASH_SEL; }
    v |= SHA_EN;
    v &= !(1 << 15); // link_mode off
    v &= !SHA_MODE_EXT_MASK;
    v &= !SHA_MODE_MASK;
    v |= SHA_MODE_SHA256 << SHA_MODE_SHIFT;
    v &= !SHA_MSG_LEN_MASK;
    v |= ((blocks as u32) << SHA_MSG_LEN_SHIFT) & SHA_MSG_LEN_MASK;
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    write_reg(SE_SHA_0_CTRL, v);
    write_reg(SE_SHA_0_CTRL, v | SHA_TRIG_1T);
    wait_not_busy()?;
    Ok(())
}

/// SHA-256 one-shot/streaming context.
pub struct Sha256 {
    total: [u32; 2],
    buf: [u8; 64],
    buf_len: usize,
    feed: bool,
}

impl Sha256 {
    /// Create a new SHA-256 context and enable SEC_ENG clock.
    pub fn new() -> Self {
        enable_sec_eng_clock();
        // init engine: mode sha256, enable, new hash
        rmw(SE_SHA_0_CTRL, |mut v| {
            v &= !SHA_MODE_EXT_MASK;
            v &= !SHA_MODE_MASK;
            v |= SHA_MODE_SHA256 << SHA_MODE_SHIFT;
            v |= SHA_EN;
            v &= !SHA_HASH_SEL;
            v &= !(1 << 15);
            v
        });
        Self { total: [0, 0], buf: [0; 64], buf_len: 0, feed: false }
    }

    fn feed_blocks(&mut self, data: &[u8], mut blocks: usize) -> Result<(), Error> {
        let mut off = 0usize;
        while blocks > 0 {
            let chunk = core::cmp::min(blocks, 4); // 256 bytes staging
            let bytes = chunk * 64;
            stage_write(0, &data[off..off + bytes]);
            core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
            trigger_blocks(nocache_addr(core::ptr::addr_of!(SHA_STAGING) as u32), chunk as u16, self.feed)?;
            self.feed = true;
            off += bytes;
            blocks -= chunk;
        }
        Ok(())
    }

    /// Feed data into the hash.
    pub fn update(&mut self, input: &[u8]) -> Result<(), Error> {
        if input.is_empty() { return Ok(()); }
        if !sec_eng_clock_enabled() { return Err(Error::ClockDisabled); }

        let mut data = input;
        self.total[0] = self.total[0].wrapping_add(data.len() as u32);
        if self.total[0] < data.len() as u32 { self.total[1] = self.total[1].wrapping_add(1); }

        // fill partial buffer
        if self.buf_len > 0 {
            let need = 64 - self.buf_len;
            if data.len() < need {
                self.buf[self.buf_len..self.buf_len + data.len()].copy_from_slice(data);
                self.buf_len += data.len();
                return Ok(());
            }
            self.buf[self.buf_len..64].copy_from_slice(&data[..need]);
            // process full buf
            stage_write(0, &self.buf);
            core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
            trigger_blocks(nocache_addr(core::ptr::addr_of!(SHA_STAGING) as u32), 1, self.feed)?;
            self.feed = true;
            self.buf_len = 0;
            data = &data[need..];
        }

        let full_blocks = data.len() / 64;
        if full_blocks > 0 {
            self.feed_blocks(&data[..full_blocks * 64], full_blocks)?;
            data = &data[full_blocks * 64..];
        }

        if !data.is_empty() {
            self.buf[..data.len()].copy_from_slice(data);
            self.buf_len = data.len();
        }
        Ok(())
    }

    /// Finalize and output 32-byte digest.
    pub fn finish(mut self, out: &mut [u8; 32]) -> Result<(), Error> {
        let total_bits: u64 = ((self.total[0] as u64) + ((self.total[1] as u64) << 32)) * 8;
        // padding: 0x80 then zeros then 8-byte big-endian length
        let mut pad = [0u8; 128];
        let mut n = self.buf_len;
        pad[..n].copy_from_slice(&self.buf[..n]);
        pad[n] = 0x80;
        n += 1;
        if n > 56 {
            // two blocks
            pad[120] = (total_bits >> 56) as u8;
            pad[121] = (total_bits >> 48) as u8;
            pad[122] = (total_bits >> 40) as u8;
            pad[123] = (total_bits >> 32) as u8;
            pad[124] = (total_bits >> 24) as u8;
            pad[125] = (total_bits >> 16) as u8;
            pad[126] = (total_bits >> 8) as u8;
            pad[127] = total_bits as u8;
            self.feed_blocks(&pad[..128], 2)?;
        } else {
            // one block
            pad[56] = (total_bits >> 56) as u8;
            pad[57] = (total_bits >> 48) as u8;
            pad[58] = (total_bits >> 40) as u8;
            pad[59] = (total_bits >> 32) as u8;
            pad[60] = (total_bits >> 24) as u8;
            pad[61] = (total_bits >> 16) as u8;
            pad[62] = (total_bits >> 8) as u8;
            pad[63] = total_bits as u8;
            self.feed_blocks(&pad[..64], 1)?;
        }

        wait_not_busy()?;
        let mut p = 0usize;
        for i in 0..8 {
            let word = read_reg(SE_SHA_0_HASH_L_0 + i * 4);
            out[p] = (word & 0xff) as u8;
            out[p + 1] = ((word >> 8) & 0xff) as u8;
            out[p + 2] = ((word >> 16) & 0xff) as u8;
            out[p + 3] = ((word >> 24) & 0xff) as u8;
            p += 4;
        }

        rmw(SE_SHA_0_CTRL, |v| (v & !SHA_HASH_SEL) & !SHA_EN);
        Ok(())
    }

    /// One-shot SHA-256.
    pub fn digest(input: &[u8], out: &mut [u8; 32]) -> Result<(), Error> {
        let mut ctx = Self::new();
        ctx.update(input)?;
        ctx.finish(out)
    }
}

impl Default for Sha256 {
    fn default() -> Self { Self::new() }
}

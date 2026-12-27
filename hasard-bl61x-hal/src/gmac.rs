//! GMAC/GMAC-link accelerator (SEC_ENG) for BL616.
//!
//! Blocking GMAC using SEC_ENG link mode. MMIO. Link struct and data must be DMA-visible;
//! we use a non-cacheable staging buffer.

use crate::pac;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Error {
    ClockDisabled,
    Timeout,
    InvalidInput,
}

const SEC_ENG_BASE: usize = pac::memory_map::SEC_ENG_BASE;
const SE_GMAC_0_CTRL: usize = 0x500;
const SE_GMAC_0_LCA: usize = 0x504;
const SE_CTRL_PROT_RD: usize = 0xF00;
const SE_GMAC_0_CTRL_PROT: usize = 0x5FC;

const GMAC_BUSY: u32 = 1 << 0;
const GMAC_TRIG_1T: u32 = 1 << 1;
const GMAC_EN: u32 = 1 << 2;
const GMAC_INT_CLR_1T: u32 = 1 << 9;

const TIMEOUT_SPINS: u32 = 4_000_000;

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
    while read_reg(SE_GMAC_0_CTRL) & GMAC_BUSY != 0 {
        core::hint::spin_loop();
        spins = spins.wrapping_add(1);
        if spins > TIMEOUT_SPINS { return Err(Error::Timeout); }
    }
    Ok(())
}

#[repr(C, align(32))]
struct LinkBuf {
    // link struct (10 u32) + data (up to 256 bytes)
    words: [u32; 10 + 64],
}
static mut GMAC_BUF: LinkBuf = LinkBuf { words: [0; 74] };

fn buf_nc() -> *mut u32 { nocache_addr(core::ptr::addr_of_mut!(GMAC_BUF) as u32) as *mut u32 }

fn le32(b: &[u8]) -> u32 { u32::from_le_bytes([b[0], b[1], b[2], b[3]]) }

pub struct Gmac { _priv: () }

impl Gmac {
    pub fn new() -> Self {
        enable_sec_eng_clock();
        // request group0 access (best effort)
        let rd = read_reg(SE_CTRL_PROT_RD);
        if ((rd >> 10) & 0x03) == 0x03 {
            write_reg(SE_GMAC_0_CTRL_PROT, 0x02);
        }
        rmw(SE_GMAC_0_CTRL, |v| v | GMAC_EN);
        Self { _priv: () }
    }

    /// Compute GHASH-like GMAC over `input` (len multiple of 16) with 128-bit key `h`.
    /// Returns 16-byte tag in `out`.
    pub fn gmac(&mut self, h: &[u8; 16], input: &[u8], out: &mut [u8; 16]) -> Result<(), Error> {
        if input.is_empty() || input.len() % 16 != 0 || input.len() > 256 { return Err(Error::InvalidInput); }
        if !sec_eng_clock_enabled() { return Err(Error::ClockDisabled); }
        let blocks = (input.len() / 16) as u32;
        let base = buf_nc();
        unsafe {
            // word0: msg_len in bits 16..31
            core::ptr::write_volatile(base.add(0), blocks << 16);
            // word1: src addr = data area after link struct
            let data_addr = base.add(10) as u32;
            core::ptr::write_volatile(base.add(1), data_addr);
            // key words
            core::ptr::write_volatile(base.add(2), le32(&h[0..4]));
            core::ptr::write_volatile(base.add(3), le32(&h[4..8]));
            core::ptr::write_volatile(base.add(4), le32(&h[8..12]));
            core::ptr::write_volatile(base.add(5), le32(&h[12..16]));
            // clear result
            for i in 6..10 { core::ptr::write_volatile(base.add(i), 0); }
            // copy data
            let dst = base.add(10) as *mut u8;
            core::ptr::copy_nonoverlapping(input.as_ptr(), dst, input.len());
        }
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);

        wait_not_busy()?;
        write_reg(SE_GMAC_0_LCA, base as u32);
        rmw(SE_GMAC_0_CTRL, |v| (v | GMAC_EN | GMAC_INT_CLR_1T) | GMAC_TRIG_1T);
        wait_not_busy()?;
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);

        unsafe {
            for i in 0..4 {
                let w = core::ptr::read_volatile(base.add(6 + i));
                let b = w.to_le_bytes();
                out[i*4..i*4+4].copy_from_slice(&b);
            }
        }
        Ok(())
    }
}

impl Default for Gmac { fn default() -> Self { Self::new() } }

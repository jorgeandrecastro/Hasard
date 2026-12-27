//! AES accelerator (SEC_ENG) for BL616.
//!
//! Blocking AES ECB/CBC/CTR using SEC_ENG. MMIO (PAC has no SEC_ENG peripheral).
//! Buffers must be accessible by SEC_ENG DMA; this driver copies through a
//! non-cacheable staging buffer for OCRAM/WRAM cache aliasing safety.

use crate::pac;

/// AES errors.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Error {
    ClockDisabled,
    Timeout,
    InvalidInput,
}

const SEC_ENG_BASE: usize = pac::memory_map::SEC_ENG_BASE;

const SE_AES_0_CTRL: usize = 0x100;
const SE_AES_0_MSA: usize = 0x104;
const SE_AES_0_MDA: usize = 0x108;
const SE_AES_0_STATUS: usize = 0x10C;
const SE_AES_0_IV_0: usize = 0x110;
const SE_AES_0_KEY_0: usize = 0x120;
const SE_AES_0_ENDIAN: usize = 0x148;

const AES_BUSY: u32 = 1 << 0;
const AES_TRIG_1T: u32 = 1 << 1;
const AES_EN: u32 = 1 << 2;
const AES_MODE_SHIFT: u32 = 3;
const AES_MODE_MASK: u32 = 0x3 << AES_MODE_SHIFT;
const AES_DEC_EN: u32 = 1 << 5;
const AES_DEC_KEY_SEL: u32 = 1 << 6;
const AES_HW_KEY_EN: u32 = 1 << 7;
const AES_INT_CLR_1T: u32 = 1 << 9;
const AES_BLOCK_MODE_SHIFT: u32 = 12;
const AES_BLOCK_MODE_MASK: u32 = 0x3 << AES_BLOCK_MODE_SHIFT;
const AES_IV_SEL: u32 = 1 << 14;
const AES_MSG_LEN_SHIFT: u32 = 16;
const AES_MSG_LEN_MASK: u32 = 0xffff << AES_MSG_LEN_SHIFT;

const AES_BLOCK_MODE_ECB: u32 = 0;
const AES_BLOCK_MODE_CTR: u32 = 1;
const AES_BLOCK_MODE_CBC: u32 = 2;

const TIMEOUT_SPINS: u32 = 4_000_000;

#[inline(always)]
fn reg(offset: usize) -> *mut u32 { (SEC_ENG_BASE + offset) as *mut u32 }
#[inline(always)]
fn read_reg(offset: usize) -> u32 { unsafe { core::ptr::read_volatile(reg(offset)) } }
#[inline(always)]
fn write_reg(offset: usize, val: u32) { unsafe { core::ptr::write_volatile(reg(offset), val) } }
#[inline(always)]
fn rmw(offset: usize, f: impl FnOnce(u32) -> u32) { let v = read_reg(offset); write_reg(offset, f(v)); }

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
    while read_reg(SE_AES_0_CTRL) & AES_BUSY != 0 {
        core::hint::spin_loop();
        spins = spins.wrapping_add(1);
        if spins > TIMEOUT_SPINS { return Err(Error::Timeout); }
    }
    Ok(())
}

#[repr(C, align(32))]
struct AlignedBuf([u8; 256]);

static mut AES_IN: AlignedBuf = AlignedBuf([0u8; 256]);
static mut AES_OUT: AlignedBuf = AlignedBuf([0u8; 256]);

fn staging_ptrs() -> (*mut u8, *mut u8) {
    let i = nocache_addr(core::ptr::addr_of_mut!(AES_IN) as u32) as *mut u8;
    let o = nocache_addr(core::ptr::addr_of_mut!(AES_OUT) as u32) as *mut u8;
    (i, o)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mode {
    Ecb,
    Ctr,
    Cbc,
}
impl Mode {
    fn bits(self) -> u32 {
        match self { Mode::Ecb => AES_BLOCK_MODE_ECB, Mode::Ctr => AES_BLOCK_MODE_CTR, Mode::Cbc => AES_BLOCK_MODE_CBC }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KeyBits {
    K128,
    K256,
}
impl KeyBits {
    fn mode_bits(self) -> u32 {
        match self { KeyBits::K128 => 0, KeyBits::K256 => 1 }
    }
}

fn le32(b: &[u8]) -> u32 { u32::from_le_bytes([b[0], b[1], b[2], b[3]]) }

/// AES engine handle.
pub struct Aes {
    _priv: (),
}

impl Aes {
    pub fn new() -> Self {
        enable_sec_eng_clock();
        // endian: BE config like SDK (0x1f)
        write_reg(SE_AES_0_ENDIAN, 0x1f);
        rmw(SE_AES_0_CTRL, |v| v | AES_EN);
        Self { _priv: () }
    }

    pub fn set_key(&mut self, key: &[u8], bits: KeyBits, mode: Mode) -> Result<(), Error> {
        let expected = match bits { KeyBits::K128 => 16, KeyBits::K256 => 32 };
        if key.len() != expected { return Err(Error::InvalidInput); }

        let mut v = read_reg(SE_AES_0_CTRL);
        v &= !AES_BLOCK_MODE_MASK;
        v |= mode.bits() << AES_BLOCK_MODE_SHIFT;
        if mode == Mode::Ctr { v |= AES_DEC_KEY_SEL; } else { v &= !AES_DEC_KEY_SEL; }
        v &= !AES_MODE_MASK;
        v &= !AES_HW_KEY_EN;
        v |= bits.mode_bits() << AES_MODE_SHIFT;
        write_reg(SE_AES_0_CTRL, v);

        write_reg(SE_AES_0_KEY_0, le32(&key[0..4]));
        write_reg(SE_AES_0_KEY_0 + 4, le32(&key[4..8]));
        write_reg(SE_AES_0_KEY_0 + 8, le32(&key[8..12]));
        write_reg(SE_AES_0_KEY_0 + 12, le32(&key[12..16]));
        if bits == KeyBits::K256 {
            write_reg(SE_AES_0_KEY_0 + 16, le32(&key[16..20]));
            write_reg(SE_AES_0_KEY_0 + 20, le32(&key[20..24]));
            write_reg(SE_AES_0_KEY_0 + 24, le32(&key[24..28]));
            write_reg(SE_AES_0_KEY_0 + 28, le32(&key[28..32]));
        }
        Ok(())
    }

    fn set_iv(&self, iv: &[u8; 16]) {
        // normal (non-XTS) BE config: LE32 words
        write_reg(SE_AES_0_IV_0, le32(&iv[0..4]));
        write_reg(SE_AES_0_IV_0 + 4, le32(&iv[4..8]));
        write_reg(SE_AES_0_IV_0 + 8, le32(&iv[8..12]));
        write_reg(SE_AES_0_IV_0 + 12, le32(&iv[12..16]));
    }

    fn crypt(&mut self, input: &[u8], output: &mut [u8], iv: Option<&[u8; 16]>, decrypt: bool) -> Result<(), Error> {
        if input.len() != output.len() || input.is_empty() || input.len() % 16 != 0 { return Err(Error::InvalidInput); }
        if !sec_eng_clock_enabled() { return Err(Error::ClockDisabled); }

        let (in_nc, out_nc) = staging_ptrs();
        let mut off = 0usize;
        let mut first = true;
        while off < input.len() {
            let n = core::cmp::min(input.len() - off, 256);
            let blocks = (n / 16) as u32;
            unsafe {
                core::ptr::copy_nonoverlapping(input[off..].as_ptr(), in_nc, n);
            }
            core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);

            wait_not_busy()?;
            let mut v = read_reg(SE_AES_0_CTRL);
            v &= !AES_TRIG_1T;
            if first {
                if let Some(iv) = iv { v &= !AES_IV_SEL; self.set_iv(iv); }
                else { v |= AES_IV_SEL; }
            } else {
                v |= AES_IV_SEL; // continue stream/cbc chain
            }
            if decrypt { v |= AES_DEC_EN; } else { v &= !AES_DEC_EN; }
            v &= !AES_MSG_LEN_MASK;
            v |= AES_INT_CLR_1T;
            v |= (blocks << AES_MSG_LEN_SHIFT) & AES_MSG_LEN_MASK;
            write_reg(SE_AES_0_CTRL, v);

            write_reg(SE_AES_0_MSA, in_nc as u32);
            write_reg(SE_AES_0_MDA, out_nc as u32);

            rmw(SE_AES_0_CTRL, |x| x | AES_TRIG_1T);
            wait_not_busy()?;
            core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
            unsafe { core::ptr::copy_nonoverlapping(out_nc as *const u8, output[off..].as_mut_ptr(), n); }

            off += n;
            first = false;
        }
        Ok(())
    }

    pub fn encrypt(&mut self, input: &[u8], output: &mut [u8], iv: Option<&[u8; 16]>) -> Result<(), Error> {
        self.crypt(input, output, iv, false)
    }
    pub fn decrypt(&mut self, input: &[u8], output: &mut [u8], iv: Option<&[u8; 16]>) -> Result<(), Error> {
        self.crypt(input, output, iv, true)
    }
}

impl Default for Aes { fn default() -> Self { Self::new() } }

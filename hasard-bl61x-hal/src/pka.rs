//! PKA (big integer) accelerator (SEC_ENG) for BL616.
//!
//! MMIO driver. Encoding derived from libpka_bl616.a disassembly + SDK header.

use crate::pac;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Error {
    ClockDisabled,
    Timeout,
    InvalidInput,
}

const SEC_ENG_BASE: usize = pac::memory_map::SEC_ENG_BASE;
const SE_PKA_0_CTRL_0: usize = 0x300;
const SE_PKA_0_RW: usize = 0x340;

const PKA_DONE_CLR_1T: u32 = 1 << 1;
const PKA_BUSY: u32 = 1 << 2;
const PKA_EN: u32 = 1 << 3;
const PKA_INT: u32 = 1 << 8;
const PKA_INT_CLR_1T: u32 = 1 << 9;
const PKA_STATUS_CLR_1T: u32 = 1 << 15;

pub const OP_LADD: u32 = 0x18;
pub const OP_LSUB: u32 = 0x17;
pub const OP_LMUL: u32 = 0x16;
pub const OP_LCMP: u32 = 0x19;
pub const OP_MOVDAT: u32 = 0x32;
pub const OP_MREM: u32 = 0x26;
pub const OP_MMUL: u32 = 0x25;
pub const OP_MSQR: u32 = 0x24;
pub const OP_MEXP: u32 = 0x23;

const TIMEOUT_SPINS: u32 = 8_000_000;

#[inline(always)] fn read_reg(offset: usize) -> u32 { unsafe { core::ptr::read_volatile((SEC_ENG_BASE + offset) as *mut u32) } }
#[inline(always)] fn write_reg(offset: usize, val: u32) { unsafe { core::ptr::write_volatile((SEC_ENG_BASE + offset) as *mut u32, val) } }

fn sec_eng_clock_enabled() -> bool {
    let glb = unsafe { &*pac::Glb::ptr() };
    glb.cgen_cfg1().read().cgen_s1_sec_eng().bit_is_set()
}
fn enable_sec_eng_clock() {
    let glb = unsafe { &*pac::Glb::ptr() };
    glb.cgen_cfg1().modify(|_, w| w.cgen_s1_sec_eng().set_bit());
}

fn wait_int() -> Result<(), Error> {
    let mut spins: u32 = 0;
    while read_reg(SE_PKA_0_CTRL_0) & PKA_INT == 0 {
        core::hint::spin_loop();
        spins = spins.wrapping_add(1);
        if spins > TIMEOUT_SPINS { return Err(Error::Timeout); }
    }
    Ok(())
}
fn clear_int() {
    let v = read_reg(SE_PKA_0_CTRL_0);
    write_reg(SE_PKA_0_CTRL_0, v | PKA_INT_CLR_1T);
    let v = read_reg(SE_PKA_0_CTRL_0);
    write_reg(SE_PKA_0_CTRL_0, v & !PKA_INT_CLR_1T);
}
fn wait_busy_clear() -> Result<(), Error> {
    let mut spins: u32 = 0;
    while read_reg(SE_PKA_0_CTRL_0) & PKA_BUSY != 0 {
        core::hint::spin_loop();
        spins = spins.wrapping_add(1);
        if spins > TIMEOUT_SPINS { return Err(Error::Timeout); }
    }
    Ok(())
}

fn op_word1(s0_idx: u8, s0_size: u8, d0_idx: u8, d0_size: u8, op: u32, lastop: bool) -> u32 {
    ((op & 0xff) << 24)
        | (((lastop as u32) & 1) << 31)
        | (((d0_size as u32) & 0xf) << 20)
        | (((d0_idx as u32) & 0xff) << 12)
        | (((s0_size as u32) & 0xf) << 8)
        | ((s0_idx as u32) & 0xff)
}

fn op2(s0_idx: u8, s0_size: u8, d0_idx: u8, d0_size: u8, s1_idx: u8, s1_size: u8, op: u32, lastop: bool) -> Result<(), Error> {
    write_reg(SE_PKA_0_RW, op_word1(s0_idx, s0_size, d0_idx, d0_size, op, lastop));
    let w2 = (((s1_size as u32) & 0xf) << 20) | (((s1_idx as u32) & 0xff) << 12);
    write_reg(SE_PKA_0_RW, w2);
    if lastop { wait_int()?; clear_int(); }
    Ok(())
}
fn op3(s0_idx: u8, s0_size: u8, d0_idx: u8, d0_size: u8, s1_idx: u8, s1_size: u8, s2_idx: u8, s2_size: u8, op: u32, lastop: bool) -> Result<(), Error> {
    write_reg(SE_PKA_0_RW, op_word1(s0_idx, s0_size, d0_idx, d0_size, op, lastop));
    let w2 = (((s2_size as u32) & 0xf) << 28) | (((s2_idx as u32) & 0xff) << 20) | (((s1_size as u32) & 0xf) << 12) | (((s1_idx as u32) & 0xff) << 4);
    // NOTE: s2 placement guessed from common PKA layout; may need hw validation.
    write_reg(SE_PKA_0_RW, w2);
    if lastop { wait_int()?; clear_int(); }
    Ok(())
}
fn op1(s0_idx: u8, s0_size: u8, d0_idx: u8, d0_size: u8, op: u32, lastop: bool) -> Result<(), Error> {
    write_reg(SE_PKA_0_RW, op_word1(s0_idx, s0_size, d0_idx, d0_size, op, lastop));
    write_reg(SE_PKA_0_RW, 0);
    if lastop { wait_int()?; clear_int(); }
    Ok(())
}

pub struct Pka { _priv: () }

impl Pka {
    pub fn new() -> Self {
        enable_sec_eng_clock();
        write_reg(SE_PKA_0_CTRL_0, 0);
        write_reg(SE_PKA_0_CTRL_0, PKA_EN);
        let v = read_reg(SE_PKA_0_CTRL_0);
        write_reg(SE_PKA_0_CTRL_0, v | 0x1000 | PKA_INT_CLR_1T | PKA_DONE_CLR_1T | PKA_STATUS_CLR_1T);
        Self { _priv: () }
    }

    /// Write integer into PKA register.
    /// `size`: reg size code (1=8 .. 10=512-bit). `len_words`: number of 32-bit words to write.
    pub fn write_be(&mut self, idx: u8, size: u8, data: &[u32], len_words: u8) -> Result<(), Error> {
        if data.len() < len_words as usize { return Err(Error::InvalidInput); }
        // header observed: (lastop<<31) | (size<<20) | (idx<<12) | len_words | 0x39000000
        let w = (1u32 << 31) | (((size as u32) & 0xf) << 20) | (((idx as u32) & 0xff) << 12) | ((len_words as u32) & 0xff) | 0x3900_0000u32;
        write_reg(SE_PKA_0_RW, w);
        for i in 0..(len_words as usize) { write_reg(SE_PKA_0_RW, data[i]); }
        Ok(())
    }

    pub fn read_be(&mut self, idx: u8, size: u8, out: &mut [u32], len_words: u8) -> Result<(), Error> {
        if out.len() < len_words as usize { return Err(Error::InvalidInput); }
        let w = 0xB800_0000u32 | (((size as u32) & 0xf) << 20) | (((idx as u32) & 0xff) << 12) | ((len_words as u32) & 0xff);
        write_reg(SE_PKA_0_RW, w);
        write_reg(SE_PKA_0_RW, 0);
        for i in 0..(len_words as usize) { out[i] = read_reg(SE_PKA_0_RW); }
        Ok(())
    }

    pub fn ladd(&mut self, s0: u8, s0s: u8, d0: u8, d0s: u8, s1: u8, s1s: u8) -> Result<(), Error> { if !sec_eng_clock_enabled(){return Err(Error::ClockDisabled);} wait_busy_clear()?; op2(s0,s0s,d0,d0s,s1,s1s,OP_LADD,true) }
    pub fn lsub(&mut self, s0: u8, s0s: u8, d0: u8, d0s: u8, s1: u8, s1s: u8) -> Result<(), Error> { if !sec_eng_clock_enabled(){return Err(Error::ClockDisabled);} wait_busy_clear()?; op2(s0,s0s,d0,d0s,s1,s1s,OP_LSUB,true) }
    pub fn lmul(&mut self, s0: u8, s0s: u8, d0: u8, d0s: u8, s1: u8, s1s: u8) -> Result<(), Error> { if !sec_eng_clock_enabled(){return Err(Error::ClockDisabled);} wait_busy_clear()?; op2(s0,s0s,d0,d0s,s1,s1s,OP_LMUL,true) }
    pub fn movdat(&mut self, s0: u8, s0s: u8, d0: u8, d0s: u8) -> Result<(), Error> { if !sec_eng_clock_enabled(){return Err(Error::ClockDisabled);} wait_busy_clear()?; op1(s0,s0s,d0,d0s,OP_MOVDAT,true) }
    pub fn mrem(&mut self, s0: u8, s0s: u8, d0: u8, d0s: u8, s2: u8, s2s: u8) -> Result<(), Error> { if !sec_eng_clock_enabled(){return Err(Error::ClockDisabled);} wait_busy_clear()?; op2(s0,s0s,d0,d0s,s2,s2s,OP_MREM,true) }
}

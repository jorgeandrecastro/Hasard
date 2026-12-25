//! Minimal DMA driver (GD32VW553 single-data DMA, 8 channels).
//!
//! Blocking memory-to-peripheral / peripheral-to-memory transfers.
//! Channel configured per transfer (no ownership model yet).
//!
//! Sub-peripheral request mapping (GD32VW55x SDK/examples): USART0 TX =
//! CH7/SUBPERI4, USART0 RX = CH2/SUBPERI4; SPI0 TX = CH3/SUBPERI3, SPI0 RX
//! = CH2/SUBPERI3.
//!
//! **Important:** on GD32VW553 the DMA reads from memory-mapped SRAM
//! addresses; flash-resident (`.rodata`/`static const`) buffers are not
//! DMA-readable. Copy flash data into an SRAM buffer before DMA (the
//! UART/SPI helpers do this / fall back to CPU where needed).

use crate::pac;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Direction {
    PeripheralToMemory = 0,
    MemoryToPeripheral = 1,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Width {
    Byte = 0,
    HalfWord = 1,
    Word = 2,
}

#[derive(Clone, Copy, Debug)]
pub struct DmaConfig {
    pub direction: Direction,
    pub periph_addr: u32,
    pub memory_addr: u32,
    pub len: u16,
    pub periph_width: Width,
    pub memory_width: Width,
    pub periph_inc: bool,
    pub memory_inc: bool,
    /// Sub-peripheral selector (DMA_SUBPERI0..7).
    pub subperi: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DmaError {
    Busy,
    Transfer,
}

const DMA_BASE: usize = pac::memory_map::DMA_BASE;
const INTF0: usize = DMA_BASE + 0x00;
const INTF1: usize = DMA_BASE + 0x04;
const INTC0: usize = DMA_BASE + 0x08;
const INTC1: usize = DMA_BASE + 0x0C;
const CH_BASE: usize = DMA_BASE + 0x10; // CH0CTL
const CH_STRIDE: usize = 0x18; // CTL,CNT,PADDR,M0ADDR,M1ADDR,FCTL

#[inline(always)]
fn reg(addr: usize) -> *mut u32 {
    addr as *mut u32
}
#[inline(always)]
unsafe fn rd(addr: usize) -> u32 {
    unsafe { core::ptr::read_volatile(reg(addr)) }
}
#[inline(always)]
unsafe fn wr(addr: usize, v: u32) {
    unsafe { core::ptr::write_volatile(reg(addr), v) }
}

fn ch_off(ch: u8) -> usize {
    CH_BASE + (ch as usize) * CH_STRIDE
}
fn ctl(ch: u8) -> usize {
    ch_off(ch)
}
fn cnt(ch: u8) -> usize {
    ch_off(ch) + 0x04
}
fn paddr(ch: u8) -> usize {
    ch_off(ch) + 0x08
}
fn m0addr(ch: u8) -> usize {
    ch_off(ch) + 0x0C
}

pub fn enable_clock() {
    let rcu = unsafe { &*(pac::memory_map::RCU_BASE as *const pac::rcu::RegisterBlock) };
    rcu.ahb1en().modify(|_, w| w.dmaen().set_bit());
}

struct FlagReg {
    intf: usize,
    intc: usize,
    shift: u8,
}

fn flag_reg(ch: u8) -> FlagReg {
    let (intf, intc) = if ch < 4 { (INTF0, INTC0) } else { (INTF1, INTC1) };
    let shift = match ch % 4 {
        0 => 0,
        1 => 6,
        2 => 16,
        _ => 22,
    };
    FlagReg { intf, intc, shift }
}

pub(crate) fn clear_flags(ch: u8) {
    let f = flag_reg(ch);
    unsafe {
        wr(f.intc, 0x3Du32 << f.shift);
    } // FEEIFC|SDEIFC|TAEIFC|HTFIFC|FTFIFC
}

pub(crate) fn read_flags(ch: u8) -> u32 {
    let f = flag_reg(ch);
    ((unsafe { rd(f.intf) }) >> f.shift) & 0x3F
}

/// Configure and start a single-data DMA transfer.
///
/// # Safety
/// `memory_addr` must be valid for the transfer duration and direction, and
/// `periph_addr` must be the correct data register for the peripheral/subperi.
pub unsafe fn start(ch: u8, cfg: DmaConfig) -> Result<(), DmaError> {
    if ch > 7 || cfg.len == 0 {
        return Err(DmaError::Transfer);
    }
    enable_clock();
    let ctl_addr = ctl(ch);
    if unsafe { rd(ctl_addr) } & 1 != 0 {
        return Err(DmaError::Busy);
    } // CHEN
    clear_flags(ch);
    unsafe {
        wr(paddr(ch), cfg.periph_addr);
        wr(m0addr(ch), cfg.memory_addr);
        wr(cnt(ch), cfg.len as u32);
        let mut v: u32 = 0;
        v |= (cfg.direction as u32 & 0x3) << 6; // TM
        v |= (cfg.periph_width as u32 & 0x3) << 11; // PWIDTH
        v |= (cfg.memory_width as u32 & 0x3) << 13; // MWIDTH
        if cfg.periph_inc {
            v |= 1 << 9;
        } // PNAGA
        if cfg.memory_inc {
            v |= 1 << 10;
        } // MNAGA
        v |= 0b10 << 16; // PRIO high
        v |= (cfg.subperi as u32 & 0x7) << 25; // PERIEN/subperi select
        wr(ctl_addr, v);
        wr(ctl_addr, v | 1); // CHEN
    }
    Ok(())
}

pub fn disable(ch: u8) {
    unsafe {
        let v = rd(ctl(ch));
        wr(ctl(ch), v & !1);
    }
}

pub fn wait(ch: u8) -> Result<(), DmaError> {
    loop {
        let f = read_flags(ch);
        let err = (f & 0b001101) != 0; // FEEIF|SDEIF|TAEIF
        let ftf = (f >> 5) & 1 != 0;
        if err {
            clear_flags(ch);
            disable(ch);
            return Err(DmaError::Transfer);
        }
        if ftf {
            clear_flags(ch);
            disable(ch);
            return Ok(());
        }
    }
}

/// Blocking memory-to-peripheral byte transfer.
pub unsafe fn write_bytes_blocking(ch: u8, periph_addr: u32, buf: &[u8], subperi: u8) -> Result<(), DmaError> {
    if buf.is_empty() {
        return Ok(());
    }
    unsafe {
        start(
            ch,
            DmaConfig {
                direction: Direction::MemoryToPeripheral,
                periph_addr,
                memory_addr: buf.as_ptr() as u32,
                len: buf.len() as u16,
                periph_width: Width::Byte,
                memory_width: Width::Byte,
                periph_inc: false,
                memory_inc: true,
                subperi,
            },
        )?;
    }
    wait(ch)
}

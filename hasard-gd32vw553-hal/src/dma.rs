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

#[cfg(feature = "dma-irq")]
mod irq {
    use super::*;
    use core::future::poll_fn;
    use core::sync::atomic::{AtomicU8, Ordering};
    use core::task::{Poll, Waker};

    const WAKER_NONE: Option<Waker> = None;
    static WAKERS: [critical_section::Mutex<core::cell::RefCell<Option<Waker>>>; 8] =
        [const { critical_section::Mutex::new(core::cell::RefCell::new(WAKER_NONE)) }; 8];
    // 0=pending, 1=ok, 2=err
    static DONE: [AtomicU8; 8] = [const { AtomicU8::new(0) }; 8];

    fn wake(ch: usize) {
        critical_section::with(|cs| {
            if let Some(w) = WAKERS[ch].borrow(cs).borrow_mut().take() {
                w.wake();
            }
        });
    }

    fn park(ch: usize, w: &Waker) {
        critical_section::with(|cs| {
            let mut slot = WAKERS[ch].borrow(cs).borrow_mut();
            match slot.as_ref() {
                Some(old) if old.will_wake(w) => {}
                _ => *slot = Some(w.clone()),
            }
        });
    }

    fn irq_line(ch: u8) -> crate::interrupt::ExternalInterrupt {
        use crate::interrupt::ExternalInterrupt as I;
        match ch {
            0 => I::DMA_Channel0,
            1 => I::DMA_Channel1,
            2 => I::DMA_Channel2,
            3 => I::DMA_Channel3,
            4 => I::DMA_Channel4,
            5 => I::DMA_Channel5,
            6 => I::DMA_Channel6,
            _ => I::DMA_Channel7,
        }
    }

    fn handle(ch: u8) {
        let f = super::read_flags(ch);
        let err = (f & 0b001101) != 0;
        let ftf = (f >> 5) & 1 != 0;
        if err || ftf {
            unsafe {
                let v = super::rd(super::ctl(ch));
                super::wr(super::ctl(ch), v & !((1u32 << 1) | (1 << 2) | (1 << 3) | (1 << 4)));
                let fctl = super::rd(super::ch_off(ch) + 0x14);
                super::wr(super::ch_off(ch) + 0x14, fctl & !(1u32 << 7)); // FEEIE
            }
            super::clear_flags(ch);
            super::disable(ch);
            DONE[ch as usize].store(if err { 2 } else { 1 }, Ordering::Release);
            wake(ch as usize);
        }
    }

    macro_rules! dma_isr {
        ($name:ident, $ch:expr) => {
            extern "C" fn $name() {
                handle($ch);
            }
        };
    }
    dma_isr!(dma_ch0, 0);
    dma_isr!(dma_ch1, 1);
    dma_isr!(dma_ch2, 2);
    dma_isr!(dma_ch3, 3);
    dma_isr!(dma_ch4, 4);
    dma_isr!(dma_ch5, 5);
    dma_isr!(dma_ch6, 6);
    dma_isr!(dma_ch7, 7);

    fn handler(ch: u8) -> crate::interrupt::Handler {
        match ch {
            0 => dma_ch0,
            1 => dma_ch1,
            2 => dma_ch2,
            3 => dma_ch3,
            4 => dma_ch4,
            5 => dma_ch5,
            6 => dma_ch6,
            _ => dma_ch7,
        }
    }

    /// Await completion of a started DMA transfer (FTF or error).
    pub async fn wait_async(ch: u8) -> Result<(), DmaError> {
        if ch > 7 {
            return Err(DmaError::Transfer);
        }
        DONE[ch as usize].store(0, Ordering::Release);
        crate::interrupt::bind(irq_line(ch), handler(ch), crate::interrupt::Priority::DEFAULT);
        unsafe {
            let v = super::rd(super::ctl(ch));
            super::wr(super::ctl(ch), v | (1 << 1) | (1 << 2) | (1 << 4)); // SDEIE TAEIE FTFIE
            let fctl = super::rd(super::ch_off(ch) + 0x14);
            super::wr(super::ch_off(ch) + 0x14, fctl | (1 << 7)); // FEEIE
        }
        poll_fn(|cx| {
            park(ch as usize, cx.waker());
            match DONE[ch as usize].load(Ordering::Acquire) {
                1 => Poll::Ready(Ok(())),
                2 => Poll::Ready(Err(DmaError::Transfer)),
                _ => {
                    // also handle already-complete case (missed IRQ) by checking flags
                    let f = super::read_flags(ch);
                    let err = (f & 0b001101) != 0;
                    let ftf = (f >> 5) & 1 != 0;
                    if err || ftf {
                        super::clear_flags(ch);
                        super::disable(ch);
                        DONE[ch as usize].store(if err { 2 } else { 1 }, Ordering::Release);
                        return if err {
                            Poll::Ready(Err(DmaError::Transfer))
                        } else {
                            Poll::Ready(Ok(()))
                        };
                    }
                    unsafe {
                        let v = super::rd(super::ctl(ch));
                        super::wr(super::ctl(ch), v | (1 << 1) | (1 << 2) | (1 << 4));
                        let fctl = super::rd(super::ch_off(ch) + 0x14);
                        super::wr(super::ch_off(ch) + 0x14, fctl | (1 << 7));
                    }
                    Poll::Pending
                }
            }
        })
        .await
    }

    /// Start and await a DMA transfer (non-blocking, IRQ/waker).
    /// # Safety
    /// Same as [`super::start`]: memory/periph must remain valid until completion.
    pub async unsafe fn transfer_async(ch: u8, cfg: DmaConfig) -> Result<(), DmaError> {
        unsafe {
            super::start(ch, cfg)?;
        }
        wait_async(ch).await
    }
}

#[cfg(feature = "dma-irq")]
pub use irq::{transfer_async, wait_async};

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

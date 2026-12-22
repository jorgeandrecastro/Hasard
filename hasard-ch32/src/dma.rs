//! Minimal DMA1 support (CH32V203).
//!
//! Provides blocking memory-to-memory transfers for hardware validation and a
//! small channel abstraction that peripheral drivers can build on.

use crate::pac;
use crate::rcc;
use ch32_metapac::dma::vals::{Dir, Pl, Size};

/// DMA1 channel index (0-based: 0 = CH1).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Dma1Channel {
    Ch1 = 0,
    Ch2 = 1,
    Ch3 = 2,
    Ch4 = 3,
    Ch5 = 4,
    Ch6 = 5,
    Ch7 = 6,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    TransferError,
}

fn ch(n: u8) -> ch32_metapac::dma::Ch {
    pac::DMA1.ch(n as usize)
}

fn clear_flags(ch_idx: u8) {
    // Write 1s to clear GIF/TCIF/HTIF/TEIF for channel.
    pac::DMA1.ifcr().write(|v| {
        v.set_gif(ch_idx as usize, true);
        v.set_tcif(ch_idx as usize, true);
        v.set_htif(ch_idx as usize, true);
        v.set_teif(ch_idx as usize, true);
    });
}

fn check_flags(ch_idx: u8) -> (bool, bool) {
    let isr = pac::DMA1.isr().read();
    (isr.tcif(ch_idx as usize), isr.teif(ch_idx as usize))
}

/// Blocking memory-to-memory copy (word/halfword/byte) on DMA1.
///
/// Uses PADDR as source and MADDR as destination (DIR=FromPeripheral), MEM2MEM=1.
/// `src` and `dst` must remain valid for the duration of the transfer.
pub unsafe fn mem2mem_copy(
    channel: Dma1Channel,
    src: *const u8,
    dst: *mut u8,
    len: u16,
    size: Size,
) -> Result<(), Error> {
    rcc::enable_dma1();
    let idx = channel as u8;
    let c = ch(idx);

    // Disable channel before configuring.
    c.cr().modify(|v| v.set_en(false));
    clear_flags(idx);

    c.par().write_value(src as u32);
    c.mar().write_value(dst as u32);
    c.ndtr().write(|v| v.set_ndt(len));

    c.cr().write(|v| {
        v.set_mem2mem(true);
        v.set_pl(Pl::HIGH);
        v.set_msize(size);
        v.set_psize(size);
        v.set_minc(true);
        v.set_pinc(true);
        v.set_circ(false);
        v.set_dir(Dir::FROMPERIPHERAL); // PADDR(src) -> MADDR(dst)
        v.set_teie(false);
        v.set_htie(false);
        v.set_tcie(false);
        v.set_en(true);
    });

    // Poll for completion / error.
    loop {
        let (tc, te) = check_flags(idx);
        if te {
            c.cr().modify(|v| v.set_en(false));
            clear_flags(idx);
            return Err(Error::TransferError);
        }
        if tc {
            c.cr().modify(|v| v.set_en(false));
            clear_flags(idx);
            return Ok(());
        }
    }
}

/// Convenience: blocking memcpy-like DMA transfer for bytes.
pub fn mem2mem_copy_u8(channel: Dma1Channel, src: &[u8], dst: &mut [u8]) -> Result<(), Error> {
    let n = src.len().min(dst.len());
    assert!(n <= u16::MAX as usize);
    unsafe { mem2mem_copy(channel, src.as_ptr(), dst.as_mut_ptr(), n as u16, Size::BITS8) }
}

/// Convenience: blocking DMA transfer for u16 words.
pub fn mem2mem_copy_u16(channel: Dma1Channel, src: &[u16], dst: &mut [u16]) -> Result<(), Error> {
    let n = src.len().min(dst.len());
    assert!(n <= u16::MAX as usize);
    unsafe {
        mem2mem_copy(
            channel,
            src.as_ptr() as *const u8,
            dst.as_mut_ptr() as *mut u8,
            n as u16,
            Size::BITS16,
        )
    }
}

/// Convenience: blocking DMA transfer for u32 words.
pub fn mem2mem_copy_u32(channel: Dma1Channel, src: &[u32], dst: &mut [u32]) -> Result<(), Error> {
    let n = src.len().min(dst.len());
    assert!(n <= u16::MAX as usize);
    unsafe {
        mem2mem_copy(
            channel,
            src.as_ptr() as *const u8,
            dst.as_mut_ptr() as *mut u8,
            n as u16,
            Size::BITS32,
        )
    }
}

/// Blocking memory-to-peripheral transfer (e.g. SPI TX).
///
/// DIR=FromMemory (MADDR -> PADDR), PINC=false, MINC=true, 8-bit.
/// Polls TCIF/TEIF. Caller must configure peripheral DMA request (e.g. SPI TXDMAEN).
///
/// # Safety
/// `periph_addr` must be a valid peripheral data register address and `buf` must
/// remain valid for the whole transfer.
pub unsafe fn write_u8_to_periph(
    channel: Dma1Channel,
    periph_addr: u32,
    buf: &[u8],
) -> Result<(), Error> {
    rcc::enable_dma1();
    let idx = channel as u8;
    let c = ch(idx);
    c.cr().modify(|v| v.set_en(false));
    clear_flags(idx);

    c.par().write_value(periph_addr);
    c.mar().write_value(buf.as_ptr() as u32);
    c.ndtr().write(|v| v.set_ndt(buf.len() as u16));
    c.cr().write(|v| {
        v.set_mem2mem(false);
        v.set_pl(Pl::HIGH);
        v.set_msize(Size::BITS8);
        v.set_psize(Size::BITS8);
        v.set_minc(true);
        v.set_pinc(false);
        v.set_circ(false);
        v.set_dir(Dir::FROMMEMORY); // MADDR -> PADDR
        v.set_teie(false);
        v.set_htie(false);
        v.set_tcie(false);
        v.set_en(true);
    });

    loop {
        let (tc, te) = check_flags(idx);
        if te {
            c.cr().modify(|v| v.set_en(false));
            clear_flags(idx);
            return Err(Error::TransferError);
        }
        if tc {
            c.cr().modify(|v| v.set_en(false));
            clear_flags(idx);
            return Ok(());
        }
    }
}

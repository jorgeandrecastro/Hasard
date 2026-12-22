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

/// Blocking peripheral-to-memory transfer (e.g. SPI RX).
///
/// DIR=FromPeripheral (PADDR -> MADDR), PINC=false, MINC=true, 8-bit.
pub unsafe fn read_u8_from_periph(
    channel: Dma1Channel,
    periph_addr: u32,
    buf: &mut [u8],
) -> Result<(), Error> {
    rcc::enable_dma1();
    let idx = channel as u8;
    let c = ch(idx);
    c.cr().modify(|v| v.set_en(false));
    clear_flags(idx);
    c.par().write_value(periph_addr);
    c.mar().write_value(buf.as_mut_ptr() as u32);
    c.ndtr().write(|v| v.set_ndt(buf.len() as u16));
    c.cr().write(|v| {
        v.set_mem2mem(false); v.set_pl(Pl::HIGH);
        v.set_msize(Size::BITS8); v.set_psize(Size::BITS8);
        v.set_minc(true); v.set_pinc(false); v.set_circ(false);
        v.set_dir(Dir::FROMPERIPHERAL);
        v.set_teie(false); v.set_htie(false); v.set_tcie(false); v.set_en(true);
    });
    loop {
        let (tc, te) = check_flags(idx);
        if te { c.cr().modify(|v| v.set_en(false)); clear_flags(idx); return Err(Error::TransferError); }
        if tc { c.cr().modify(|v| v.set_en(false)); clear_flags(idx); return Ok(()); }
    }
}

/// Blocking full-duplex peripheral transfer (RX P->M + TX M->P), 8-bit.
pub unsafe fn duplex_u8(
    rx_channel: Dma1Channel,
    tx_channel: Dma1Channel,
    periph_addr: u32,
    tx_buf: &[u8],
    rx_buf: &mut [u8],
) -> Result<(), Error> {
    let n = tx_buf.len().min(rx_buf.len());
    assert!(n <= u16::MAX as usize);
    rcc::enable_dma1();
    let rx = ch(rx_channel as u8); let tx = ch(tx_channel as u8);
    let rx_idx = rx_channel as u8; let tx_idx = tx_channel as u8;
    rx.cr().modify(|v| v.set_en(false)); tx.cr().modify(|v| v.set_en(false));
    clear_flags(rx_idx); clear_flags(tx_idx);
    rx.par().write_value(periph_addr); rx.mar().write_value(rx_buf.as_mut_ptr() as u32); rx.ndtr().write(|v| v.set_ndt(n as u16));
    rx.cr().write(|v| { v.set_mem2mem(false); v.set_pl(Pl::HIGH); v.set_msize(Size::BITS8); v.set_psize(Size::BITS8); v.set_minc(true); v.set_pinc(false); v.set_circ(false); v.set_dir(Dir::FROMPERIPHERAL); v.set_teie(false); v.set_htie(false); v.set_tcie(false); v.set_en(true); });
    tx.par().write_value(periph_addr); tx.mar().write_value(tx_buf.as_ptr() as u32); tx.ndtr().write(|v| v.set_ndt(n as u16));
    tx.cr().write(|v| { v.set_mem2mem(false); v.set_pl(Pl::HIGH); v.set_msize(Size::BITS8); v.set_psize(Size::BITS8); v.set_minc(true); v.set_pinc(false); v.set_circ(false); v.set_dir(Dir::FROMMEMORY); v.set_teie(false); v.set_htie(false); v.set_tcie(false); v.set_en(true); });
    let (mut rx_done, mut tx_done) = (false, false);
    loop {
        let (tc_r, te_r) = check_flags(rx_idx); let (tc_t, te_t) = check_flags(tx_idx);
        if te_r || te_t { rx.cr().modify(|v| v.set_en(false)); tx.cr().modify(|v| v.set_en(false)); clear_flags(rx_idx); clear_flags(tx_idx); return Err(Error::TransferError); }
        if tc_r && !rx_done { rx_done = true; rx.cr().modify(|v| v.set_en(false)); clear_flags(rx_idx); }
        if tc_t && !tx_done { tx_done = true; tx.cr().modify(|v| v.set_en(false)); clear_flags(tx_idx); }
        if rx_done && tx_done { return Ok(()); }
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

/// IRQ number for DMA1 channels 1-7 (CH32V203).
pub const fn dma1_irq(channel: Dma1Channel) -> u16 {
    27 + (channel as u16)
}

#[cfg(feature = "dma-irq")]
pub mod irq {
    use super::*;
    use core::cell::RefCell;
    use core::future::poll_fn;
    use core::task::{Context, Poll, Waker};
    use critical_section::Mutex;
    use core::sync::atomic::{AtomicU32, Ordering};

    static WAKERS: [Mutex<RefCell<Option<Waker>>>; 7] = [const { Mutex::new(RefCell::new(None)) }; 7];
    static COUNT: [AtomicU32; 7] = [const { AtomicU32::new(0) }; 7];

    pub fn irq_count(channel: Dma1Channel) -> u32 {
        COUNT[channel as usize].load(Ordering::Relaxed)
    }

    fn on_irq(idx: usize) {
        COUNT[idx].fetch_add(1, Ordering::Relaxed);
        let c = pac::DMA1.ch(idx);
        // Mask interrupts; do NOT clear TC/TE flags here (the future reads them).
        c.cr().modify(|v| { v.set_tcie(false); v.set_teie(false); v.set_htie(false); });
        critical_section::with(|cs| {
            if let Some(w) = WAKERS[idx].borrow_ref_mut(cs).take() { w.wake(); }
        });
    }

    fn register(idx: usize, cx: &Context<'_>) {
        critical_section::with(|cs| {
            let mut slot = WAKERS[idx].borrow_ref_mut(cs);
            match &*slot {
                Some(w) if w.will_wake(cx.waker()) => {}
                _ => *slot = Some(cx.waker().clone()),
            }
        });
    }

    /// Async memory-to-peripheral transfer (DMA TC/TE IRQ driven).
    ///
    /// # Safety
    /// `periph_addr` must be a valid peripheral register address; `buf` must remain
    /// valid until this future completes.
    pub async unsafe fn write_u8_to_periph_async(
        channel: Dma1Channel,
        periph_addr: u32,
        buf: &[u8],
    ) -> Result<(), Error> {
        if buf.is_empty() { return Ok(()); }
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
            v.set_dir(Dir::FROMMEMORY);
            v.set_teie(true);
            v.set_htie(false);
            v.set_tcie(true);
            v.set_en(true);
        });
        crate::interrupt::enable(dma1_irq(channel));

        poll_fn(|cx| {
            let (tc, te) = check_flags(idx);
            if te {
                c.cr().modify(|v| { v.set_en(false); v.set_tcie(false); v.set_teie(false); });
                clear_flags(idx);
                return Poll::Ready(Err(Error::TransferError));
            }
            if tc {
                c.cr().modify(|v| { v.set_en(false); v.set_tcie(false); v.set_teie(false); });
                clear_flags(idx);
                return Poll::Ready(Ok(()));
            }
            register(idx as usize, cx);
            // arm IRQs then re-check (avoid missed wake)
            c.cr().modify(|v| { v.set_tcie(true); v.set_teie(true); });
            let (tc2, te2) = check_flags(idx);
            if te2 || tc2 {
                // let next poll / IRQ path handle; wake now
                cx.waker().wake_by_ref();
            }
            Poll::Pending
        }).await
    }

    /// Async peripheral-to-memory transfer (DMA TC/TE IRQ driven).
    ///
    /// # Safety
    /// `periph_addr` must be a valid peripheral register address; `buf` must remain
    /// valid until this future completes.
    pub async unsafe fn read_u8_from_periph_async(
        channel: Dma1Channel,
        periph_addr: u32,
        buf: &mut [u8],
    ) -> Result<(), Error> {
        if buf.is_empty() { return Ok(()); }
        rcc::enable_dma1();
        let idx = channel as u8;
        let c = ch(idx);
        c.cr().modify(|v| v.set_en(false));
        clear_flags(idx);

        c.par().write_value(periph_addr);
        c.mar().write_value(buf.as_mut_ptr() as u32);
        c.ndtr().write(|v| v.set_ndt(buf.len() as u16));
        c.cr().write(|v| {
            v.set_mem2mem(false);
            v.set_pl(Pl::HIGH);
            v.set_msize(Size::BITS8);
            v.set_psize(Size::BITS8);
            v.set_minc(true);
            v.set_pinc(false);
            v.set_circ(false);
            v.set_dir(Dir::FROMPERIPHERAL);
            v.set_teie(true);
            v.set_htie(false);
            v.set_tcie(true);
            v.set_en(true);
        });
        crate::interrupt::enable(dma1_irq(channel));

        poll_fn(|cx| {
            let (tc, te) = check_flags(idx);
            if te {
                c.cr().modify(|v| { v.set_en(false); v.set_tcie(false); v.set_teie(false); });
                clear_flags(idx);
                return Poll::Ready(Err(Error::TransferError));
            }
            if tc {
                c.cr().modify(|v| { v.set_en(false); v.set_tcie(false); v.set_teie(false); });
                clear_flags(idx);
                return Poll::Ready(Ok(()));
            }
            register(idx as usize, cx);
            c.cr().modify(|v| { v.set_tcie(true); v.set_teie(true); });
            let (tc2, te2) = check_flags(idx);
            if te2 || tc2 { cx.waker().wake_by_ref(); }
            Poll::Pending
        }).await
    }

    /// Async full-duplex peripheral transfer (RX P->M + TX M->P), 8-bit, DMA IRQ driven.
    ///
    /// # Safety
    /// `periph_addr` must be a valid peripheral register address; buffers must remain
    /// valid until this future completes.
    pub async unsafe fn duplex_u8_async(
        rx_channel: Dma1Channel,
        tx_channel: Dma1Channel,
        periph_addr: u32,
        tx_buf: &[u8],
        rx_buf: &mut [u8],
    ) -> Result<(), Error> {
        let n = tx_buf.len().min(rx_buf.len());
        if n == 0 { return Ok(()); }
        assert!(n <= u16::MAX as usize);
        rcc::enable_dma1();
        let rx = ch(rx_channel as u8); let tx = ch(tx_channel as u8);
        let rx_idx = rx_channel as u8; let tx_idx = tx_channel as u8;
        rx.cr().modify(|v| v.set_en(false)); tx.cr().modify(|v| v.set_en(false));
        clear_flags(rx_idx); clear_flags(tx_idx);
        rx.par().write_value(periph_addr); rx.mar().write_value(rx_buf.as_mut_ptr() as u32); rx.ndtr().write(|v| v.set_ndt(n as u16));
        rx.cr().write(|v| { v.set_mem2mem(false); v.set_pl(Pl::HIGH); v.set_msize(Size::BITS8); v.set_psize(Size::BITS8); v.set_minc(true); v.set_pinc(false); v.set_circ(false); v.set_dir(Dir::FROMPERIPHERAL); v.set_teie(true); v.set_htie(false); v.set_tcie(true); v.set_en(true); });
        tx.par().write_value(periph_addr); tx.mar().write_value(tx_buf.as_ptr() as u32); tx.ndtr().write(|v| v.set_ndt(n as u16));
        tx.cr().write(|v| { v.set_mem2mem(false); v.set_pl(Pl::HIGH); v.set_msize(Size::BITS8); v.set_psize(Size::BITS8); v.set_minc(true); v.set_pinc(false); v.set_circ(false); v.set_dir(Dir::FROMMEMORY); v.set_teie(true); v.set_htie(false); v.set_tcie(true); v.set_en(true); });
        crate::interrupt::enable(dma1_irq(rx_channel));
        crate::interrupt::enable(dma1_irq(tx_channel));

        let mut rx_done = false;
        let mut tx_done = false;
        poll_fn(|cx| {
            let (tc_r, te_r) = check_flags(rx_idx);
            let (tc_t, te_t) = check_flags(tx_idx);
            if te_r || te_t {
                rx.cr().modify(|v| { v.set_en(false); v.set_tcie(false); v.set_teie(false); });
                tx.cr().modify(|v| { v.set_en(false); v.set_tcie(false); v.set_teie(false); });
                clear_flags(rx_idx); clear_flags(tx_idx);
                return Poll::Ready(Err(Error::TransferError));
            }
            if tc_r && !rx_done { rx_done = true; rx.cr().modify(|v| { v.set_en(false); v.set_tcie(false); v.set_teie(false); }); clear_flags(rx_idx); }
            if tc_t && !tx_done { tx_done = true; tx.cr().modify(|v| { v.set_en(false); v.set_tcie(false); v.set_teie(false); }); clear_flags(tx_idx); }
            if rx_done && tx_done { return Poll::Ready(Ok(())); }
            if !rx_done { register(rx_idx as usize, cx); rx.cr().modify(|v| { v.set_tcie(true); v.set_teie(true); }); }
            if !tx_done { register(tx_idx as usize, cx); tx.cr().modify(|v| { v.set_tcie(true); v.set_teie(true); }); }
            let (tc_r2, te_r2) = check_flags(rx_idx);
            let (tc_t2, te_t2) = check_flags(tx_idx);
            if te_r2 || te_t2 || (!rx_done && tc_r2) || (!tx_done && tc_t2) { cx.waker().wake_by_ref(); }
            Poll::Pending
        }).await
    }

    #[unsafe(no_mangle)] extern "C" fn DMA1_CHANNEL1() { on_irq(0); }
    #[unsafe(no_mangle)] extern "C" fn DMA1_CHANNEL2() { on_irq(1); }
    #[unsafe(no_mangle)] extern "C" fn DMA1_CHANNEL3() { on_irq(2); }
    #[unsafe(no_mangle)] extern "C" fn DMA1_CHANNEL4() { on_irq(3); }
    #[unsafe(no_mangle)] extern "C" fn DMA1_CHANNEL5() { on_irq(4); }
    #[unsafe(no_mangle)] extern "C" fn DMA1_CHANNEL6() { on_irq(5); }
    #[unsafe(no_mangle)] extern "C" fn DMA1_CHANNEL7() { on_irq(6); }
}

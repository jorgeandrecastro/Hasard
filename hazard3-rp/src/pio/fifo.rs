use crate::RegExt;
use core::future::Future;
use core::marker::PhantomData;
use core::pin::Pin as FuturePin;
use core::task::{Context, Poll};

use super::Instance;
use super::irq::{RXNEMPTY_MASK, TXNFULL_MASK};
use crate::dma::{self, Transfer, Word};
use crate::mode;

/// Generates a "read FDEBUG flag for this SM, then clear it" accessor.
macro_rules! fdebug_flag {
    ($(#[$meta:meta])* $name:ident, $get:ident, $set:ident) => {
        $(#[$meta])*
        pub fn $name(&self) -> bool {
            let fdebug = PIO::PIO.fdebug();
            let hit = fdebug.read().$get() & (1 << SM) != 0;
            if hit {
                fdebug.write(|w| w.$set(1 << SM));
            }
            hit
        }
    };
}

/// Future that waits for TX-FIFO to become writable
#[must_use = "futures do nothing unless you `.await` or poll them"]
pub struct FifoOutFuture<'a, 'd, PIO: Instance, const SM: usize> {
    sm_tx: &'a mut StateMachineTx<'d, PIO, SM>,
    value: u32,
}

impl<'a, 'd, PIO: Instance, const SM: usize> FifoOutFuture<'a, 'd, PIO, SM> {
    /// Create a new future waiting for TX-FIFO to become writable.
    pub fn new(sm: &'a mut StateMachineTx<'d, PIO, SM>, value: u32) -> Self {
        FifoOutFuture { sm_tx: sm, value }
    }
}

impl<'a, 'd, PIO: Instance, const SM: usize> Future for FifoOutFuture<'a, 'd, PIO, SM> {
    type Output = ();
    fn poll(self: FuturePin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let value = self.value;
        if self.get_mut().sm_tx.try_push(value) {
            Poll::Ready(())
        } else {
            PIO::state().wakers.fifo_out()[SM].register(cx.waker());
            PIO::PIO.irqs(0).inte().write_set(|m| {
                m.0 = TXNFULL_MASK << SM;
            });
            Poll::Pending
        }
    }
}

impl<'a, 'd, PIO: Instance, const SM: usize> Drop for FifoOutFuture<'a, 'd, PIO, SM> {
    fn drop(&mut self) {
        PIO::PIO.irqs(0).inte().write_clear(|m| {
            m.0 = TXNFULL_MASK << SM;
        });
    }
}

/// Future that waits for RX-FIFO to become readable.
#[must_use = "futures do nothing unless you `.await` or poll them"]
pub struct FifoInFuture<'a, 'd, PIO: Instance, const SM: usize> {
    sm_rx: &'a mut StateMachineRx<'d, PIO, SM>,
}

impl<'a, 'd, PIO: Instance, const SM: usize> FifoInFuture<'a, 'd, PIO, SM> {
    /// Create future that waits for RX-FIFO to become readable.
    pub fn new(sm: &'a mut StateMachineRx<'d, PIO, SM>) -> Self {
        FifoInFuture { sm_rx: sm }
    }
}

impl<'a, 'd, PIO: Instance, const SM: usize> Future for FifoInFuture<'a, 'd, PIO, SM> {
    type Output = u32;
    fn poll(mut self: FuturePin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if let Some(v) = self.sm_rx.try_pull() {
            Poll::Ready(v)
        } else {
            PIO::state().wakers.fifo_in()[SM].register(cx.waker());
            PIO::PIO.irqs(0).inte().write_set(|m| {
                m.0 = RXNEMPTY_MASK << SM;
            });
            Poll::Pending
        }
    }
}

impl<'a, 'd, PIO: Instance, const SM: usize> Drop for FifoInFuture<'a, 'd, PIO, SM> {
    fn drop(&mut self) {
        PIO::PIO.irqs(0).inte().write_clear(|m| {
            m.0 = RXNEMPTY_MASK << SM;
        });
    }
}

/// Type representing a state machine RX FIFO.
pub struct StateMachineRx<'d, PIO: Instance, const SM: usize> {
    pio: PhantomData<&'d mut PIO>,
}

impl<'d, PIO: Instance, const SM: usize> StateMachineRx<'d, PIO, SM> {
    pub(super) const fn new() -> Self {
        Self { pio: PhantomData }
    }

    /// Check if RX FIFO is empty.
    pub fn empty(&self) -> bool {
        PIO::PIO.fstat().read().rxempty() & (1u8 << SM) != 0
    }

    /// Check if RX FIFO is full.
    pub fn full(&self) -> bool {
        PIO::PIO.fstat().read().rxfull() & (1u8 << SM) != 0
    }

    /// Check RX FIFO level.
    pub fn level(&self) -> u8 {
        (PIO::PIO.flevel().read().0 >> (SM * 8 + 4)) as u8 & 0x0f
    }

    fdebug_flag!(
        /// Check if state machine has stalled on full RX FIFO.
        stalled,
        rxstall,
        set_rxstall
    );

    fdebug_flag!(
        /// Check if RX FIFO underflow (i.e. read-on-empty by the system) has occurred.
        underflowed,
        rxunder,
        set_rxunder
    );

    /// Pull data from RX FIFO.
    ///
    /// This function doesn't check if there is data available to be read.
    /// If the rx FIFO is empty, an undefined value is returned. If you only
    /// want to pull if data is available, use `try_pull` instead.
    pub fn pull(&mut self) -> u32 {
        PIO::PIO.rxf(SM).read()
    }

    /// Attempt pulling data from RX FIFO.
    pub fn try_pull(&mut self) -> Option<u32> {
        if self.empty() {
            return None;
        }
        Some(self.pull())
    }

    /// Wait for RX FIFO readable.
    pub fn wait_pull<'a>(&'a mut self) -> FifoInFuture<'a, 'd, PIO, SM> {
        FifoInFuture::new(self)
    }

    /// Get the Data Request value for the RX FIFO.
    ///
    /// This value can be used to configure DMA channel pacing.
    pub fn dreq(&self) -> crate::pac::dma::vals::TreqSel {
        crate::pac::dma::vals::TreqSel::from(PIO::PIO_NO * 8 + SM as u8 + 4)
    }

    /// Get the address of the RX FIFO.
    ///
    /// This address can be used to configure DMA transfers from the FIFO.
    /// To manually read a word from the FIFO, use [`try_pull`][`Self::try_pull`]
    /// or [`pull`][`Self::pull`].
    pub fn fifo_address(&self) -> *mut u32 {
        PIO::PIO.rxf(SM).as_ptr()
    }

    /// Prepare DMA transfer from RX FIFO.
    pub fn dma_pull<'a, W: Word>(
        &'a mut self,
        ch: &'a mut dma::Channel<'_, mode::Async>,
        data: &'a mut [W],
        bswap: bool,
    ) -> Transfer<'a> {
        unsafe { ch.read(self.fifo_address() as *const W, data, self.dreq(), bswap) }
    }

    /// Prepare a repeated DMA transfer from RX FIFO.
    pub fn dma_pull_discard<'a, W: Word>(
        &'a mut self,
        ch: &'a mut dma::Channel<'_, mode::Async>,
        len: usize,
    ) -> Transfer<'a> {
        unsafe { ch.read_discard(self.fifo_address(), len, self.dreq()) }
    }
}

/// Type representing a state machine TX FIFO.
pub struct StateMachineTx<'d, PIO: Instance, const SM: usize> {
    pio: PhantomData<&'d mut PIO>,
}

impl<'d, PIO: Instance, const SM: usize> StateMachineTx<'d, PIO, SM> {
    pub(super) const fn new() -> Self {
        Self { pio: PhantomData }
    }

    /// Check if TX FIFO is empty.
    pub fn empty(&self) -> bool {
        PIO::PIO.fstat().read().txempty() & (1u8 << SM) != 0
    }

    /// Check if TX FIFO is full.
    pub fn full(&self) -> bool {
        PIO::PIO.fstat().read().txfull() & (1u8 << SM) != 0
    }

    /// Check TX FIFO level.
    pub fn level(&self) -> u8 {
        (PIO::PIO.flevel().read().0 >> (SM * 8)) as u8 & 0x0f
    }

    fdebug_flag!(
        /// Check if state machine has stalled on empty TX FIFO.
        stalled,
        txstall,
        set_txstall
    );

    fdebug_flag!(
        /// Check if FIFO overflowed.
        overflowed,
        txover,
        set_txover
    );

    /// Force push data to TX FIFO.
    pub fn push(&mut self, v: u32) {
        PIO::PIO.txf(SM).write_value(v);
    }

    /// Attempt to push data to TX FIFO.
    pub fn try_push(&mut self, v: u32) -> bool {
        if self.full() {
            return false;
        }
        self.push(v);
        true
    }

    /// Wait until FIFO is ready for writing.
    pub fn wait_push<'a>(&'a mut self, value: u32) -> FifoOutFuture<'a, 'd, PIO, SM> {
        FifoOutFuture::new(self, value)
    }

    /// Get the Data Request value for the TX FIFO.
    ///
    /// This value can be used to configure DMA channel pacing.
    pub fn dreq(&self) -> crate::pac::dma::vals::TreqSel {
        crate::pac::dma::vals::TreqSel::from(PIO::PIO_NO * 8 + SM as u8)
    }

    /// Get the address of the TX FIFO.
    ///
    /// To manually read a word from the FIFO, use [`try_push`][`Self::try_push`]
    /// or [`push`][`Self::push`].
    pub fn fifo_address(&self) -> *mut u32 {
        PIO::PIO.txf(SM).as_ptr()
    }

    /// Prepare a DMA transfer to TX FIFO.
    pub fn dma_push<'a, W: Word>(
        &'a mut self,
        ch: &'a mut dma::Channel<'_, mode::Async>,
        data: &'a [W],
        bswap: bool,
    ) -> Transfer<'a> {
        unsafe { ch.write(data, self.fifo_address() as *mut W, self.dreq(), bswap) }
    }

    /// Prepare a repeated DMA transfer to TX FIFO.
    pub fn dma_push_zeros<'a, W: Word>(
        &'a mut self,
        ch: &'a mut dma::Channel<'_, mode::Async>,
        len: usize,
    ) -> Transfer<'a> {
        unsafe { ch.write_zeros(len, self.fifo_address() as *mut W, self.dreq()) }
    }
}

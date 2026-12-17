//! DMA0 driver for BL616 (4 channels).
//!
//! Minimal blocking API. Supports memory-to-memory copy and raw configured
//! transfers (periph/mem). Uses DMA0 only (base 0x2000C000).

use crate::pac;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Channel {
    Ch0 = 0,
    Ch1 = 1,
    Ch2 = 2,
    Ch3 = 3,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Width {
    Byte = 0,
    HalfWord = 1,
    Word = 2,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Burst {
    Incr1 = 0,
    Incr4 = 1,
    Incr8 = 2,
    Incr16 = 3,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Direction {
    MemToMem = 0,
    MemToPeriph = 1,
    PeriphToMem = 2,
    PeriphToPeriph = 3,
}

/// DMA request IDs (BL616 DMA0).
pub mod request {
    pub const NONE: u8 = 0;
    pub const UART0_RX: u8 = 0;
    pub const UART0_TX: u8 = 1;
    pub const UART1_RX: u8 = 2;
    pub const UART1_TX: u8 = 3;
    pub const I2C0_RX: u8 = 6;
    pub const I2C0_TX: u8 = 7;
    pub const SPI0_RX: u8 = 10;
    pub const SPI0_TX: u8 = 11;
    pub const I2S_RX: u8 = 16;
    pub const I2S_TX: u8 = 17;
    pub const ADC: u8 = 22;
    pub const DAC: u8 = 23;
}

/// Transfer descriptor.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TransferConfig {
    pub src: u32,
    pub dst: u32,
    /// Transfer count in units of `src_width`.
    pub len: u16,
    pub src_width: Width,
    pub dst_width: Width,
    pub src_inc: bool,
    pub dst_inc: bool,
    pub src_burst: Burst,
    pub dst_burst: Burst,
    pub direction: Direction,
    pub src_req: u8,
    pub dst_req: u8,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Error {
    Dma,
}

/// DMA0 handle.
pub struct Dma {
    dma: pac::Dma,
}

impl Dma {
    /// Takes DMA0 and enables it (DMA0 clock + global enable).
    pub fn new(dma: pac::Dma) -> Self {
        let glb = unsafe { &*pac::Glb::ptr() };
        glb.dma_cfg0().modify(|r, w| unsafe {
            let mut v = r.dma_clk_en().bits();
            v |= 0x0F; // CH0-3
            w.dma_clk_en().bits(v)
        });
        dma.dma_top_config().modify(|_, w| w.dma_e().set_bit());
        Self { dma }
    }

    pub fn channel(&mut self, ch: Channel) -> DmaChannel<'_> {
        DmaChannel { dma: &self.dma, ch }
    }

    pub fn free(self) -> pac::Dma {
        self.dma
    }
}

pub struct DmaChannel<'d> {
    dma: &'d pac::Dma,
    ch: Channel,
}

impl<'d> DmaChannel<'d> {
    fn mask(&self) -> u32 {
        1 << (self.ch as u32)
    }

    pub fn configure(&mut self, cfg: TransferConfig) {
        let mask = self.mask();
        // disable
        match self.ch {
            Channel::Ch0 => {
                self.dma.dma_c0config().modify(|_, w| w.dma_e().clear_bit());
            }
            Channel::Ch1 => {
                self.dma.dma_c1config().modify(|_, w| w.dma_e().clear_bit());
            }
            Channel::Ch2 => {
                self.dma.dma_c2config().modify(|_, w| w.dma_e().clear_bit());
            }
            Channel::Ch3 => {
                self.dma.dma_c3config().modify(|_, w| w.dma_e().clear_bit());
            }
        }
        // clear status
        self.dma.dma_inttcclear().write(|w| unsafe { w.bits(mask) });
        self.dma.dma_interrclr().write(|w| unsafe { w.bits(mask) });

        macro_rules! apply {
            ($src:ident,$dst:ident,$lli:ident,$ctrl:ident,$cfgreg:ident) => {{
                self.dma.$src().write(|w| unsafe { w.bits(cfg.src) });
                self.dma.$dst().write(|w| unsafe { w.bits(cfg.dst) });
                self.dma.$lli().write(|w| unsafe { w.bits(0) });
                self.dma.$ctrl().write(|w| unsafe {
                    w.dma_transfersize().bits(cfg.len);
                    w.dma_sbsize().bits(cfg.src_burst as u8);
                    w.dma_dbsize().bits(cfg.dst_burst as u8);
                    w.dma_swidth().bits(cfg.src_width as u8);
                    w.dma_dwidth().bits(cfg.dst_width as u8);
                    w.dma_si().bit(cfg.src_inc);
                    w.dma_di().bit(cfg.dst_inc);
                    w.dma_i().clear_bit();
                    w
                });
                self.dma.$cfgreg().write(|w| unsafe {
                    w.dma_srcperipheral().bits(cfg.src_req);
                    w.dma_dstperipheral().bits(cfg.dst_req);
                    w.dma_flowcntrl().bits(cfg.direction as u8);
                    w.dma_ie().set_bit();
                    w.dma_itc().set_bit();
                    w.dma_e().clear_bit();
                    w
                });
            }};
        }
        match self.ch {
            Channel::Ch0 => apply!(dma_c0srcaddr, dma_c0dstaddr, dma_c0lli, dma_c0control, dma_c0config),
            Channel::Ch1 => apply!(dma_c1srcaddr, dma_c1dstaddr, dma_c1lli, dma_c1control, dma_c1config),
            Channel::Ch2 => apply!(dma_c2srcaddr, dma_c2dstaddr, dma_c2lli, dma_c2control, dma_c2config),
            Channel::Ch3 => apply!(dma_c3srcaddr, dma_c3dstaddr, dma_c3lli, dma_c3control, dma_c3config),
        }
    }

    pub fn start(&mut self) {
        match self.ch {
            Channel::Ch0 => {
                self.dma.dma_c0config().modify(|_, w| w.dma_e().set_bit());
            }
            Channel::Ch1 => {
                self.dma.dma_c1config().modify(|_, w| w.dma_e().set_bit());
            }
            Channel::Ch2 => {
                self.dma.dma_c2config().modify(|_, w| w.dma_e().set_bit());
            }
            Channel::Ch3 => {
                self.dma.dma_c3config().modify(|_, w| w.dma_e().set_bit());
            }
        }
    }

    pub fn busy(&self) -> bool {
        (self.dma.dma_enbldchns().read().bits() & self.mask()) != 0
    }

    pub fn is_complete(&self) -> bool {
        (self.dma.dma_inttcstatus().read().bits() & self.mask()) != 0
    }

    pub fn is_error(&self) -> bool {
        (self.dma.dma_interrorstatus().read().bits() & self.mask()) != 0
    }

    pub fn clear(&mut self) {
        let mask = self.mask();
        self.dma.dma_inttcclear().write(|w| unsafe { w.bits(mask) });
        self.dma.dma_interrclr().write(|w| unsafe { w.bits(mask) });
    }

    pub fn wait(&mut self) -> Result<(), Error> {
        loop {
            if self.is_error() {
                self.clear();
                self.disable();
                return Err(Error::Dma);
            }
            if self.is_complete() {
                self.clear();
                return Ok(());
            }
        }
    }

    fn disable(&mut self) {
        match self.ch {
            Channel::Ch0 => {
                self.dma.dma_c0config().modify(|_, w| w.dma_e().clear_bit());
            }
            Channel::Ch1 => {
                self.dma.dma_c1config().modify(|_, w| w.dma_e().clear_bit());
            }
            Channel::Ch2 => {
                self.dma.dma_c2config().modify(|_, w| w.dma_e().clear_bit());
            }
            Channel::Ch3 => {
                self.dma.dma_c3config().modify(|_, w| w.dma_e().clear_bit());
            }
        }
    }

    /// Blocking memory-to-memory copy (byte units).
    pub fn copy_mem(&mut self, src: &[u8], dst: &mut [u8]) -> Result<(), Error> {
        let n = src.len().min(dst.len()).min(u16::MAX as usize);
        if n == 0 {
            return Ok(());
        }
        self.configure(TransferConfig {
            src: src.as_ptr() as u32,
            dst: dst.as_mut_ptr() as u32,
            len: n as u16,
            src_width: Width::Byte,
            dst_width: Width::Byte,
            src_inc: true,
            dst_inc: true,
            src_burst: Burst::Incr1,
            dst_burst: Burst::Incr1,
            direction: Direction::MemToMem,
            src_req: request::NONE,
            dst_req: request::NONE,
        });
        self.start();
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        let r = self.wait();
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        r
    }
}

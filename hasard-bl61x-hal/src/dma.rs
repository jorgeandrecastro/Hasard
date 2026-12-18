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
    Timeout,
}

/// DMA0 handle.
pub struct Dma {
    dma: pac::Dma,
}

fn dma_addr(addr: u32) -> u32 {
    // DMA must use non-cacheable alias for OCRAM/WRAM.
    if (0x6200_0000..0x6400_0000).contains(&addr) {
        addr & !0x4000_0000
    } else {
        addr
    }
}

impl Dma {
    /// Takes DMA0 and enables it (clock/reset + global enable).
    pub fn new(dma: pac::Dma) -> Self {
        let glb = unsafe { &*pac::Glb::ptr() };
        // reset DMA pulse (SDK GLB_AHB_MCU_Software_Reset DMA): clear-set-clear
        glb.swrst_cfg1().modify(|_, w| w.swrst_s1c().clear_bit());
        glb.swrst_cfg1().modify(|_, w| w.swrst_s1c().set_bit());
        glb.swrst_cfg1().modify(|_, w| w.swrst_s1c().clear_bit());
        // clocks: master + slave + per-channel
        glb.cgen_cfg0().modify(|_, w| w.cgen_m_dma().set_bit());
        glb.cgen_cfg1().modify(|_, w| w.cgen_s1_dma().set_bit());
        glb.dma_cfg0().modify(|r, w| unsafe {
            let mut v = r.dma_clk_en().bits();
            v |= 0x0F; // CH0-3
            w.dma_clk_en().bits(v)
        });
        // global enable
        let top = 0x2000_C030usize;
        let v = unsafe { core::ptr::read_volatile(top as *const u32) };
        unsafe { core::ptr::write_volatile(top as *mut u32, v | 0x1) };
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

        let src = dma_addr(cfg.src);
        let dst = dma_addr(cfg.dst);

        macro_rules! apply {
            ($src:ident,$dst:ident,$lli:ident,$ctrl:ident,$cfgreg:ident) => {{
                self.dma.$src().write(|w| unsafe { w.bits(src) });
                self.dma.$dst().write(|w| unsafe { w.bits(dst) });
                self.dma.$lli().write(|w| unsafe { w.bits(0) });
                // Use raw bits for control: PAC field names/positions are suspect for BL616.
                // DMA_CxControl: [11:0] TransferSize, [13:12] SBSize, [14] dst_min_mode,
                // [16:15] DBSize, [17] dst_add_mode, [20:18] SWidth, [22:21] DWidth,
                // [25:23] fix_cnt, [26] SI, [27] DI, [30:28] Prot, [31] I.
                let mut ctrl: u32 = 0;
                ctrl |= (cfg.len as u32) & 0x0fff;
                ctrl |= ((cfg.src_burst as u32) & 0x3) << 12;
                ctrl |= ((cfg.dst_burst as u32) & 0x3) << 15;
                ctrl |= ((cfg.src_width as u32) & 0x3) << 18;
                ctrl |= ((cfg.dst_width as u32) & 0x3) << 21;
                if cfg.src_inc {
                    ctrl |= 1 << 26;
                }
                if cfg.dst_inc {
                    ctrl |= 1 << 27;
                }
                // bit31 (I/TC) must be set for terminal count to complete.
                ctrl |= 1 << 31;
                self.dma.$ctrl().write(|w| unsafe { w.bits(ctrl) });
                // Raw config: avoid PAC field-position ambiguity.
                let mut c: u32 = 0;
                c |= ((cfg.src_req as u32) & 0x1f) << 1;
                c |= ((cfg.dst_req as u32) & 0x1f) << 6;
                c |= ((cfg.direction as u32) & 0x7) << 11;
                c |= 1 << 14; // IE
                c |= 1 << 15; // ITC
                self.dma.$cfgreg().write(|w| unsafe { w.bits(c) });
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
        let base = 0x2000_C000usize + 0x100 + (self.ch as usize) * 0x100;
        let cfg = unsafe { core::ptr::read_volatile((base + 0x10) as *const u32) };
        unsafe { core::ptr::write_volatile((base + 0x10) as *mut u32, cfg | 1) };
    }

    pub fn busy(&self) -> bool {
        (self.dma.dma_enbldchns().read().bits() & self.mask()) != 0
    }

    pub fn is_complete(&self) -> bool {
        (self.dma.dma_rawinttcstatus().read().bits() & self.mask()) != 0
    }

    pub fn is_error(&self) -> bool {
        (self.dma.dma_rawinterrorstatus().read().bits() & self.mask()) != 0
    }

    pub fn clear(&mut self) {
        let mask = self.mask();
        self.dma.dma_inttcclear().write(|w| unsafe { w.bits(mask) });
        self.dma.dma_interrclr().write(|w| unsafe { w.bits(mask) });
    }

    pub fn wait(&mut self) -> Result<(), Error> {
        let mut spins: u32 = 0;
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
            spins = spins.wrapping_add(1);
            if spins > 4_000_000 {
                self.clear();
                self.disable();
                return Err(Error::Timeout);
            }
            core::hint::spin_loop();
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
    ///
    /// Uses non-cacheable OCRAM/WRAM aliases when needed. For cacheable RAM
    /// buffers this performs a small CPU bounce to keep coherency (no dcache ops).
    pub fn copy_mem(&mut self, src: &[u8], dst: &mut [u8]) -> Result<(), Error> {
        let n = src.len().min(dst.len()).min(u16::MAX as usize);
        if n == 0 {
            return Ok(());
        }
        let src_ptr = src.as_ptr() as u32;
        let dst_ptr = dst.as_mut_ptr() as u32;
        let src_dma = dma_addr(src_ptr);
        let dst_dma = dma_addr(dst_ptr);
        unsafe {
            if src_dma != src_ptr {
                let nc = src_dma as *mut u8;
                let c = src.as_ptr();
                for i in 0..n {
                    nc.add(i).write_volatile(c.add(i).read_volatile());
                }
            }
            if dst_dma != dst_ptr {
                let nc = dst_dma as *mut u8;
                let c = dst.as_ptr() as *const u8;
                for i in 0..n {
                    nc.add(i).write_volatile(c.add(i).read_volatile());
                }
            }
        }
        self.configure(TransferConfig {
            src: src_dma,
            dst: dst_dma,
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
        unsafe {
            if dst_dma != dst_ptr {
                let nc = dst_dma as *const u8;
                let c = dst.as_mut_ptr();
                for i in 0..n {
                    c.add(i).write_volatile(nc.add(i).read_volatile());
                }
            }
        }
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        r
    }
}

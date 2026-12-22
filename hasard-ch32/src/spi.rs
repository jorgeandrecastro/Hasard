//! Blocking SPI master driver for CH32V203 (SPI1/SPI2).
//!
//! Mode 0/1/2/3, 8-bit, MSB first, software NSS (SSM/SSI). CS is managed by
//! the caller (drive a GPIO low before, high after).
//!
//! SPI1 default pins (no remap): PA5=SCK, PA6=MISO, PA7=MOSI.
//! SPI2 pins: PB13=SCK, PB14=MISO, PB15=MOSI.

use core::fmt;
use core::hint::spin_loop;

use crate::gpio::{Mode, Speed, PA5, PA6, PA7, PB13, PB14, PB15};
use crate::pac;
use pac::spi::Spi as Regs;
use pac::spi::vals::BaudRate as PacBaudRate;

#[cfg(feature = "spi-irq")]
use core::future::poll_fn;
#[cfg(feature = "spi-irq")]
use core::task::Poll;

/// SPI error.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Error {
    /// Overrun.
    Overrun,
    /// Mode fault.
    ModeFault,
    /// Timeout.
    Timeout,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Overrun => f.write_str("spi overrun"),
            Self::ModeFault => f.write_str("spi mode fault"),
            Self::Timeout => f.write_str("spi timeout"),
        }
    }
}

impl embedded_hal::spi::Error for Error {
    fn kind(&self) -> embedded_hal::spi::ErrorKind {
        match self {
            Self::Overrun => embedded_hal::spi::ErrorKind::Overrun,
            Self::ModeFault => embedded_hal::spi::ErrorKind::ModeFault,
            Self::Timeout => embedded_hal::spi::ErrorKind::Other,
        }
    }
}

/// SPI mode (CPOL/CPHA).
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum SpiMode {
    Mode0,
    Mode1,
    Mode2,
    Mode3,
}

impl SpiMode {
    const fn cpol_cpha(self) -> (bool, bool) {
        match self {
            Self::Mode0 => (false, false),
            Self::Mode1 => (false, true),
            Self::Mode2 => (true, false),
            Self::Mode3 => (true, true),
        }
    }
}

/// Clock divider from PCLK.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[repr(u8)]
pub enum BaudRate {
    Div2 = 0,
    Div4 = 1,
    Div8 = 2,
    Div16 = 3,
    Div32 = 4,
    Div64 = 5,
    Div128 = 6,
    Div256 = 7,
}

impl BaudRate {
    fn to_pac(self) -> PacBaudRate {
        PacBaudRate::from_bits(self as u8)
    }
}

/// SPI configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Config {
    pub mode: SpiMode,
    pub baud_rate: BaudRate,
    pub bit_order_msb: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            mode: SpiMode::Mode0,
            baud_rate: BaudRate::Div8,
            bit_order_msb: true,
        }
    }
}

impl Config {
    pub const fn new() -> Self {
        Self {
            mode: SpiMode::Mode0,
            baud_rate: BaudRate::Div8,
            bit_order_msb: true,
        }
    }
    #[must_use]
    pub const fn mode(mut self, mode: SpiMode) -> Self { self.mode = mode; self }
    #[must_use]
    pub const fn baud_rate(mut self, baud_rate: BaudRate) -> Self { self.baud_rate = baud_rate; self }
    #[must_use]
    pub const fn lsb_first(mut self) -> Self { self.bit_order_msb = false; self }
}

mod sealed {
    pub trait Instance {
        fn regs() -> crate::pac::spi::Spi;
        fn enable_clock();
        #[cfg(feature = "spi-irq")]
        const INDEX: usize;
        #[cfg(feature = "spi-irq")]
        const IRQ: u16;
    }
}
pub(crate) use sealed::Instance;

/// SPI1 (PA5=SCK, PA6=MISO, PA7=MOSI).
pub struct Spi1;
impl Instance for Spi1 {
    fn regs() -> Regs { pac::SPI1 }
    fn enable_clock() { crate::rcc::enable_spi1(); }
    #[cfg(feature = "spi-irq")]
    const INDEX: usize = 0;
    #[cfg(feature = "spi-irq")]
    const IRQ: u16 = 51;
}

/// SPI2 (PB13=SCK, PB14=MISO, PB15=MOSI).
pub struct Spi2;
impl Instance for Spi2 {
    fn regs() -> Regs { pac::SPI2 }
    fn enable_clock() { crate::rcc::enable_spi2(); }
    #[cfg(feature = "spi-irq")]
    const INDEX: usize = 1;
    #[cfg(feature = "spi-irq")]
    const IRQ: u16 = 52;
}

/// SPI master bus.
pub struct Spi<T: Instance, SCK, MISO, MOSI> {
    regs: Regs,
    _sck: SCK,
    _miso: MISO,
    _mosi: MOSI,
    _inst: core::marker::PhantomData<T>,
}

impl<T: Instance, SCK, MISO, MOSI> Spi<T, SCK, MISO, MOSI> {
    fn configure(&mut self, config: Config) {
        let (cpol, cpha) = config.mode.cpol_cpha();
        let regs = self.regs;
        regs.ctlr1().modify(|v| v.set_spe(false));
        regs.ctlr1().write(|v| {
            v.set_cpha(cpha);
            v.set_cpol(cpol);
            v.set_mstr(true);
            v.set_br(config.baud_rate.to_pac());
            v.set_lsbfirst(!config.bit_order_msb);
            v.set_ssi(true);
            v.set_ssm(true);
            v.set_rxonly(false);
            v.set_dff(false); // 8-bit
            v.set_bidimode(false);
            v.set_crcen(false);
        });
        regs.ctlr2().write(|_| {});
        regs.ctlr1().modify(|v| v.set_spe(true));
    }

    fn check_errors(&self) -> Result<(), Error> {
        let sr = self.regs.statr().read();
        if sr.ovr() {
            // clear OVR by reading DR then SR
            let _ = self.regs.datar().read();
            let _ = self.regs.statr().read();
            return Err(Error::Overrun);
        }
        if sr.modf() {
            return Err(Error::ModeFault);
        }
        Ok(())
    }

    fn transfer_byte(&mut self, byte: u8) -> Result<u8, Error> {
        let mut spins: u32 = 0;
        while !self.regs.statr().read().txe() {
            self.check_errors()?;
            spins += 1;
            if spins > 2_000_000 { return Err(Error::Timeout); }
            spin_loop();
        }
        self.regs.datar().write(|v| v.set_datar(byte as u16));
        spins = 0;
        while !self.regs.statr().read().rxne() {
            self.check_errors()?;
            spins += 1;
            if spins > 2_000_000 { return Err(Error::Timeout); }
            spin_loop();
        }
        let rx = self.regs.datar().read().datar() as u8;
        Ok(rx)
    }

    fn flush(&mut self) -> Result<(), Error> {
        let mut spins: u32 = 0;
        while self.regs.statr().read().bsy() {
            self.check_errors()?;
            spins += 1;
            if spins > 2_000_000 { return Err(Error::Timeout); }
            spin_loop();
        }
        let sr = self.regs.statr().read();
        if sr.ovr() { let _ = self.regs.datar().read(); let _ = self.regs.statr().read(); }
        Ok(())
    }

    /// Number of SPI IRQ handler entries observed (meaningful with `spi-irq`).
    pub fn irq_count(&self) -> u32 {
        #[cfg(feature = "spi-irq")]
        { return irq::irq_count::<T>(); }
        #[cfg(not(feature = "spi-irq"))]
        { 0 }
    }

    /// Blocking TX-only DMA write.
    ///
    /// Uses SPI TXDMAEN + DMA1 memory->peripheral. Polls DMA TC, then waits
    /// TXE+BSY so the last byte is fully shifted out (safe to deassert CS after).
    /// Drains RX bytes/OVR produced by master clocking.
    ///
    /// Typical DMA1 channels (CH32V203): SPI1_TX=CH3, SPI1_RX=CH2, SPI2_TX=CH5, SPI2_RX=CH4.
    pub fn write_dma_blocking(&mut self, write: &[u8], dma_channel: crate::dma::Dma1Channel) -> Result<(), Error> {
        if write.is_empty() { return Ok(()); }
        let dr_addr = self.regs.datar().as_ptr() as u32;
        let mut spins: u32 = 0;
        while self.regs.statr().read().bsy() { spins += 1; if spins > 2_000_000 { return Err(Error::Timeout); } spin_loop(); }
        while self.regs.statr().read().rxne() { let _ = self.regs.datar().read().datar(); }
        let _ = self.regs.statr().read();
        self.regs.ctlr2().modify(|v| v.set_txdmaen(true));
        let res = unsafe { crate::dma::write_u8_to_periph(dma_channel, dr_addr, write) };
        self.regs.ctlr2().modify(|v| v.set_txdmaen(false));
        spins = 0; while !self.regs.statr().read().txe() { spins += 1; if spins > 2_000_000 { return Err(Error::Timeout); } spin_loop(); }
        spins = 0; while self.regs.statr().read().bsy() { spins += 1; if spins > 2_000_000 { return Err(Error::Timeout); } spin_loop(); }
        while self.regs.statr().read().rxne() { let _ = self.regs.datar().read().datar(); }
        let _ = self.regs.statr().read();
        res.map_err(|_| Error::Timeout)
    }

    /// Blocking full-duplex DMA transfer (master): RX DMA (P->M) + TX DMA (M->P).
    /// Typical CH32V203: SPI1 RX=CH2 TX=CH3, SPI2 RX=CH4 TX=CH5.
    pub fn transfer_dma_blocking(&mut self, write: &[u8], read: &mut [u8], tx_ch: crate::dma::Dma1Channel, rx_ch: crate::dma::Dma1Channel) -> Result<(), Error> {
        let n = write.len().min(read.len());
        if n == 0 { return Ok(()); }
        let dr_addr = self.regs.datar().as_ptr() as u32;
        let mut spins: u32 = 0;
        while self.regs.statr().read().bsy() { spins += 1; if spins > 2_000_000 { return Err(Error::Timeout); } spin_loop(); }
        while self.regs.statr().read().rxne() { let _ = self.regs.datar().read().datar(); }
        let _ = self.regs.statr().read();
        self.regs.ctlr2().modify(|v| { v.set_rxdmaen(true); v.set_txdmaen(true); });
        let res = unsafe { crate::dma::duplex_u8(rx_ch, tx_ch, dr_addr, &write[..n], &mut read[..n]) };
        self.regs.ctlr2().modify(|v| { v.set_rxdmaen(false); v.set_txdmaen(false); });
        spins = 0; while self.regs.statr().read().bsy() { spins += 1; if spins > 2_000_000 { return Err(Error::Timeout); } spin_loop(); }
        let _ = self.regs.statr().read();
        res.map_err(|_| Error::Timeout)
    }

    /// Async TX-only DMA write (DMA IRQ driven, no polling for DMA completion).
    ///
    /// Uses SPI TXDMAEN + DMA1 memory->peripheral. Awaits DMA TC/TE IRQ, then
    /// waits for TXE+BSY so the last byte is fully shifted out.
    ///
    /// Typical DMA1 channels (CH32V203): SPI1_TX=CH3, SPI2_TX=CH5.
    #[cfg(feature = "dma-irq")]
    pub async fn write_dma_async(&mut self, write: &[u8], dma_channel: crate::dma::Dma1Channel) -> Result<(), Error> {
        if write.is_empty() { return Ok(()); }
        let dr_addr = self.regs.datar().as_ptr() as u32;
        // ensure idle
        let mut spins: u32 = 0;
        while self.regs.statr().read().bsy() {
            spins += 1; if spins > 2_000_000 { return Err(Error::Timeout); }
            core::hint::spin_loop();
        }
        while self.regs.statr().read().rxne() { let _ = self.regs.datar().read().datar(); }
        let _ = self.regs.statr().read();

        self.regs.ctlr2().modify(|v| v.set_txdmaen(true));
        let res = unsafe { crate::dma::irq::write_u8_to_periph_async(dma_channel, dr_addr, write).await };
        self.regs.ctlr2().modify(|v| v.set_txdmaen(false));

        // wait last byte shifted out (short: <= 1 byte time)
        spins = 0;
        while !self.regs.statr().read().txe() {
            spins += 1; if spins > 2_000_000 { return Err(Error::Timeout); }
            core::hint::spin_loop();
        }
        spins = 0;
        while self.regs.statr().read().bsy() {
            spins += 1; if spins > 2_000_000 { return Err(Error::Timeout); }
            core::hint::spin_loop();
        }
        while self.regs.statr().read().rxne() { let _ = self.regs.datar().read().datar(); }
        let _ = self.regs.statr().read();
        res.map_err(|_| Error::Timeout)
    }

    #[cfg(feature = "spi-irq")]
    async fn transfer_byte_async(&mut self, byte: u8) -> Result<u8, Error> {
        irq::wait_txe::<T>(self.regs).await?;
        self.regs.datar().write(|v| v.set_datar(byte as u16));
        irq::wait_rxne::<T>(self.regs).await?;
        let rx = self.regs.datar().read().datar() as u8;
        self.check_errors()?;
        Ok(rx)
    }

    #[cfg(feature = "spi-irq")]
    async fn flush_async(&mut self) -> Result<(), Error> {
        let mut spins: u32 = 0;
        while self.regs.statr().read().bsy() {
            self.check_errors()?;
            spins += 1;
            if spins > 2_000_000 { return Err(Error::Timeout); }
            let _ = poll_fn(|cx| { cx.waker().wake_by_ref(); Poll::Ready(()) }).await;
        }
        let sr = self.regs.statr().read();
        if sr.ovr() { let _ = self.regs.datar().read(); let _ = self.regs.statr().read(); }
        Ok(())
    }
}

impl Spi<Spi1, PA5, PA6, PA7> {
    /// Create SPI1 master on PA5(SCK)/PA6(MISO)/PA7(MOSI).
    pub fn new_spi1(sck: PA5, miso: PA6, mosi: PA7, config: Config) -> Self {
        Spi1::enable_clock();
        crate::rcc::enable_gpioa();
        let mut sck = sck; let mut miso = miso; let mut mosi = mosi;
        sck.configure(Mode::AlternatePushPull(Speed::Mhz50));
        mosi.configure(Mode::AlternatePushPull(Speed::Mhz50));
        miso.configure(Mode::Input(crate::gpio::Pull::Up));
        let mut this = Self { regs: pac::SPI1, _sck: sck, _miso: miso, _mosi: mosi, _inst: core::marker::PhantomData };
        this.configure(config);
        #[cfg(feature = "spi-irq")]
        { crate::interrupt::enable(Spi1::IRQ); }
        this
    }
}

impl Spi<Spi2, PB13, PB14, PB15> {
    /// Create SPI2 master on PB13(SCK)/PB14(MISO)/PB15(MOSI).
    pub fn new_spi2(sck: PB13, miso: PB14, mosi: PB15, config: Config) -> Self {
        Spi2::enable_clock();
        crate::rcc::enable_gpiob();
        let mut sck = sck; let mut miso = miso; let mut mosi = mosi;
        sck.configure(Mode::AlternatePushPull(Speed::Mhz50));
        mosi.configure(Mode::AlternatePushPull(Speed::Mhz50));
        miso.configure(Mode::Input(crate::gpio::Pull::Up));
        let mut this = Self { regs: pac::SPI2, _sck: sck, _miso: miso, _mosi: mosi, _inst: core::marker::PhantomData };
        this.configure(config);
        #[cfg(feature = "spi-irq")]
        { crate::interrupt::enable(Spi2::IRQ); }
        this
    }
}

impl<T: Instance, SCK, MISO, MOSI> embedded_hal::spi::ErrorType for Spi<T, SCK, MISO, MOSI> {
    type Error = Error;
}

/// Async SPI device wrapper (single bus, software CS) for `embedded-hal-async` SpiDevice consumers.
#[cfg(feature = "spi-irq")]
pub struct ExclusiveDevice<BUS, CS> {
    bus: BUS,
    cs: CS,
}

#[cfg(feature = "spi-irq")]
impl<BUS, CS> ExclusiveDevice<BUS, CS> {
    pub fn new(bus: BUS, cs: CS) -> Self {
        Self { bus, cs }
    }
}

#[cfg(feature = "spi-irq")]
impl<BUS, CS> embedded_hal::spi::ErrorType for ExclusiveDevice<BUS, CS>
where
    BUS: embedded_hal::spi::ErrorType,
{
    type Error = BUS::Error;
}

#[cfg(feature = "spi-irq")]
impl<BUS, CS> embedded_hal_async::spi::SpiDevice<u8> for ExclusiveDevice<BUS, CS>
where
    BUS: embedded_hal_async::spi::SpiBus<u8>,
    CS: embedded_hal::digital::OutputPin,
{
    async fn transaction(
        &mut self,
        operations: &mut [embedded_hal::spi::Operation<'_, u8>],
    ) -> Result<(), Self::Error> {
        let _ = self.cs.set_low();
        let op_res = async {
            for op in operations {
                match op {
                    embedded_hal::spi::Operation::Read(buf) => {
                        embedded_hal_async::spi::SpiBus::read(&mut self.bus, buf).await?
                    }
                    embedded_hal::spi::Operation::Write(buf) => {
                        embedded_hal_async::spi::SpiBus::write(&mut self.bus, buf).await?
                    }
                    embedded_hal::spi::Operation::Transfer(read, write) => {
                        embedded_hal_async::spi::SpiBus::transfer(&mut self.bus, read, write).await?
                    }
                    embedded_hal::spi::Operation::TransferInPlace(buf) => {
                        embedded_hal_async::spi::SpiBus::transfer_in_place(&mut self.bus, buf).await?
                    }
                    embedded_hal::spi::Operation::DelayNs(_) => {
                        // no-op; small delays not required for GC9A01 at these speeds
                    }
                }
            }
            Ok::<(), BUS::Error>(())
        }
        .await;
        let _ = self.cs.set_high();
        let res = op_res?;
        embedded_hal_async::spi::SpiBus::flush(&mut self.bus).await?;
        Ok(res)
    }
}

impl<T: Instance, SCK, MISO, MOSI> embedded_hal::spi::SpiBus<u8> for Spi<T, SCK, MISO, MOSI> {
    fn read(&mut self, words: &mut [u8]) -> Result<(), Self::Error> {
        for w in words.iter_mut() {
            *w = self.transfer_byte(0xFF)?;
        }
        self.flush()
    }

    fn write(&mut self, words: &[u8]) -> Result<(), Self::Error> {
        for &b in words {
            let _ = self.transfer_byte(b)?;
        }
        self.flush()
    }

    fn transfer(&mut self, read: &mut [u8], write: &[u8]) -> Result<(), Self::Error> {
        let len = read.len().max(write.len());
        for i in 0..len {
            let tx = write.get(i).copied().unwrap_or(0xFF);
            let rx = self.transfer_byte(tx)?;
            if let Some(r) = read.get_mut(i) { *r = rx; }
        }
        self.flush()
    }

    fn transfer_in_place(&mut self, words: &mut [u8]) -> Result<(), Self::Error> {
        for w in words.iter_mut() {
            *w = self.transfer_byte(*w)?;
        }
        self.flush()
    }

    fn flush(&mut self) -> Result<(), Self::Error> {
        Spi::flush(self)
    }
}

#[cfg(feature = "spi-irq")]
impl<T: Instance, SCK, MISO, MOSI> embedded_hal_async::spi::SpiBus<u8> for Spi<T, SCK, MISO, MOSI> {
    async fn read(&mut self, words: &mut [u8]) -> Result<(), Self::Error> {
        for w in words.iter_mut() { *w = self.transfer_byte_async(0xFF).await?; }
        self.flush_async().await
    }
    async fn write(&mut self, words: &[u8]) -> Result<(), Self::Error> {
        for &b in words { let _ = self.transfer_byte_async(b).await?; }
        self.flush_async().await
    }
    async fn transfer(&mut self, read: &mut [u8], write: &[u8]) -> Result<(), Self::Error> {
        let len = read.len().max(write.len());
        for i in 0..len {
            let tx = write.get(i).copied().unwrap_or(0xFF);
            let rx = self.transfer_byte_async(tx).await?;
            if let Some(r) = read.get_mut(i) { *r = rx; }
        }
        self.flush_async().await
    }
    async fn transfer_in_place(&mut self, words: &mut [u8]) -> Result<(), Self::Error> {
        for w in words.iter_mut() { *w = self.transfer_byte_async(*w).await?; }
        self.flush_async().await
    }
    async fn flush(&mut self) -> Result<(), Self::Error> {
        self.flush_async().await
    }
}

#[cfg(feature = "spi-irq")]
mod irq {
    use super::*;
    use core::cell::RefCell;
    use core::task::{Context, Waker};
    use critical_section::Mutex;
    use core::sync::atomic::{AtomicU32, Ordering};

    static WAKERS: [Mutex<RefCell<Option<Waker>>>; 2] = [const { Mutex::new(RefCell::new(None)) }; 2];
    static COUNT: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];

    pub(super) fn irq_count<T: Instance>() -> u32 { COUNT[T::INDEX].load(Ordering::Relaxed) }

    fn on_irq(index: usize, regs: Regs) {
        COUNT[index].fetch_add(1, Ordering::Relaxed);
        // Mask all interrupt sources; the task will re-arm as needed.
        regs.ctlr2().modify(|v| { v.set_txeie(false); v.set_rxneie(false); v.set_errie(false); });
        critical_section::with(|cs| {
            if let Some(w) = WAKERS[index].borrow_ref_mut(cs).take() { w.wake(); }
        });
    }

    fn register(index: usize, cx: &Context<'_>) {
        critical_section::with(|cs| {
            let mut slot = WAKERS[index].borrow_ref_mut(cs);
            match &*slot {
                Some(w) if w.will_wake(cx.waker()) => {}
                _ => *slot = Some(cx.waker().clone()),
            }
        });
    }

    pub(super) async fn wait_txe<T: Instance>(regs: Regs) -> Result<(), Error> {
        poll_fn(|cx| {
            let sr = regs.statr().read();
            if sr.ovr() || sr.modf() {
                regs.ctlr2().modify(|v| { v.set_txeie(false); v.set_errie(false); });
                return Poll::Ready(Err(if sr.ovr() { Error::Overrun } else { Error::ModeFault }));
            }
            if sr.txe() {
                regs.ctlr2().modify(|v| v.set_txeie(false));
                return Poll::Ready(Ok(()));
            }
            register(T::INDEX, cx);
            regs.ctlr2().modify(|v| { v.set_txeie(true); v.set_errie(true); });
            cx.waker().wake_by_ref();
            Poll::Pending
        }).await
    }

    pub(super) async fn wait_rxne<T: Instance>(regs: Regs) -> Result<(), Error> {
        poll_fn(|cx| {
            let sr = regs.statr().read();
            if sr.ovr() || sr.modf() {
                regs.ctlr2().modify(|v| { v.set_rxneie(false); v.set_errie(false); });
                return Poll::Ready(Err(if sr.ovr() { Error::Overrun } else { Error::ModeFault }));
            }
            if sr.rxne() {
                regs.ctlr2().modify(|v| v.set_rxneie(false));
                return Poll::Ready(Ok(()));
            }
            register(T::INDEX, cx);
            regs.ctlr2().modify(|v| { v.set_rxneie(true); v.set_errie(true); });
            cx.waker().wake_by_ref();
            Poll::Pending
        }).await
    }

    #[unsafe(no_mangle)]
    extern "C" fn SPI1() { on_irq(0, pac::SPI1); }
    #[unsafe(no_mangle)]
    extern "C" fn SPI2() { on_irq(1, pac::SPI2); }
}

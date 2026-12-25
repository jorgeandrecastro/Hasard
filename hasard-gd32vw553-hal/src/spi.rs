//! Blocking SPI master driver for the GD32VW553 `SPI0` (the only SPI
//! instance on this chip), plus the `embedded-hal`/`embedded-hal-async`
//! bus/device traits.
//!
//! 8-bit transfers, MSB first, software NSS (chip select is a plain
//! GPIO managed by [`ExclusiveDevice`]). Pin routing (e.g. SPI0:
//! PA5=SCL/SCK, PA6=MISO, PA7=MOSI, AF5) and the SPI clock enable in
//! RCU are the caller's job. The async bus implementation is
//! cooperative: transfers run to completion inside the call (the
//! futures are ready on first poll), like the CH32 HAL's non-IRQ path.

use core::convert::Infallible;

use embedded_hal::digital::OutputPin;
use embedded_hal::spi::{Mode, Phase, Polarity};

use crate::pac;

/// SPI configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Config {
    /// SPI mode (clock polarity/phase), e.g. `embedded_hal::spi::MODE_0`.
    pub mode: Mode,
    /// Target SCL frequency in Hz.
    pub frequency_hz: u32,
    /// Frequency of the clock feeding SPI0 (APB clock), in Hz.
    pub input_clock_hz: u32,
}

impl Config {
    /// Configuration for `frequency_hz` from an `input_clock_hz` SPI clock.
    pub const fn new(mode: Mode, frequency_hz: u32, input_clock_hz: u32) -> Self {
        Self {
            mode,
            frequency_hz,
            input_clock_hz,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            mode: Mode {
                polarity: Polarity::IdleLow,
                phase: Phase::CaptureOnFirstTransition,
            },
            frequency_hz: 1_000_000,
            input_clock_hz: 16_000_000,
        }
    }
}

/// Blocking SPI0 master (8-bit words, MSB first, software NSS).
pub struct Spi {
    regs: pac::Spi,
    dma: Option<(u8, u8, u8)>, // (tx_ch, rx_ch, subperi)
}

/// `SPI0` alias (single instance on this chip).
pub type Spi0 = Spi;

fn prescaler(input_clock_hz: u32, frequency_hz: u32) -> u8 {
    // CKPSC divisor = 2^(psc+1), psc in 0..=7 (2..=256).
    let mut psc: u32 = 0;
    while psc < 7 {
        let divisor = 1u32 << (psc + 2);
        if input_clock_hz / frequency_hz.max(1) <= divisor {
            break;
        }
        psc += 1;
    }
    psc as u8
}

impl Spi {
    /// Creates and enables the SPI master (software NSS inactive-high).
    pub fn new(regs: pac::Spi, config: Config) -> Self {
        let spi = Self { regs, dma: None };
        let psc = prescaler(config.input_clock_hz, config.frequency_hz);
        let (ckpl, ckph) = match (config.mode.polarity, config.mode.phase) {
            (Polarity::IdleLow, Phase::CaptureOnFirstTransition) => (false, false),
            (Polarity::IdleLow, Phase::CaptureOnSecondTransition) => (false, true),
            (Polarity::IdleHigh, Phase::CaptureOnFirstTransition) => (true, false),
            (Polarity::IdleHigh, Phase::CaptureOnSecondTransition) => (true, true),
        };

        spi.regs.ctl0().modify(|_r, w| {
            w.spien().clear_bit();
            w.mstmod().set_bit(); // master mode
            if ckpl {
                w.ckpl().set_bit();
            } else {
                w.ckpl().clear_bit();
            }
            if ckph {
                w.ckph().set_bit();
            } else {
                w.ckph().clear_bit();
            }
            w.lf().clear_bit(); // MSB first
            w.ro().clear_bit(); // full duplex
            w.ff16().clear_bit(); // 8-bit frames
            w.crcen().clear_bit();
            w.bden().clear_bit();
            w.bdoen().clear_bit();
            w.swnssen().set_bit(); // software NSS
            w.swnss().set_bit(); // NSS inactive (not driven on the pin)
            unsafe { w.psc().bits(psc) }
        });
        spi.regs
            .ctl1()
            .modify(|_r, w| w.dmaren().clear_bit().dmaten().clear_bit());
        spi.regs.ctl0().modify(|_r, w| w.spien().set_bit());
        spi
    }

    fn transfer_byte_blocking(&mut self, byte: u8) -> u8 {
        while self.regs.stat().read().tbe().bit_is_clear() {}
        self.regs.data().write(|w| unsafe { w.data().bits(u16::from(byte)) });
        while self.regs.stat().read().rbne().bit_is_clear() {}
        self.regs.data().read().data().bits() as u8
    }

    /// Enables DMA-backed TX for subsequent `write`/`SpiBus` calls.
    /// `tx_ch`/`rx_ch`/`subperi`: SPI0 TX=CH3 RX=CH2 SUBPERI3 (examples).
    ///
    /// RX DMA drains the bytes clocked during TX to prevent SPI RX
    /// overrun (full-duplex), so writes stay continuous (no chunk gaps).
    ///
    /// **Important:** GD32VW553 DMA reads memory addresses (SRAM), not
    /// flash-mapped const data. Buffers whose address is not in SRAM are
    /// sent by CPU automatically (and a failed DMA on an SRAM buffer
    /// falls back to CPU). This avoids corrupted pixels when blitting a
    /// `static` sprite stored in flash.
    pub fn with_tx_dma(mut self, tx_ch: u8, rx_ch: u8, subperi: u8) -> Self {
        self.dma = Some((tx_ch, rx_ch, subperi));
        self
    }

    /// Writes `data` using DMA channel `tx_ch` (blocking, TX only).
    ///
    /// `subperi` is the DMA sub-peripheral request (GD32VW55x examples:
    /// SPI0 = CH3 / SUBPERI3). Received bytes are discarded (O VR handled
    /// by reading DR is not needed in master TX-only; for full-duplex use
    /// `transfer_dma_blocking`).
    pub fn write_dma_blocking(&mut self, tx_ch: u8, subperi: u8, data: &[u8]) -> Result<(), crate::dma::DmaError> {
        self.write_dma_blocking_rx(tx_ch, tx_ch, subperi, false, data)
    }

    fn write_dma_blocking_rx(
        &mut self,
        tx_ch: u8,
        rx_ch: u8,
        subperi: u8,
        rx_drain: bool,
        data: &[u8],
    ) -> Result<(), crate::dma::DmaError> {
        if data.is_empty() {
            return Ok(());
        }
        let periph_addr = (&*self.regs as *const pac::spi::RegisterBlock as u32) + 0x0C;
        let mut off = 0usize;
        while off < data.len() {
            let n = core::cmp::min(data.len() - off, u16::MAX as usize);
            let ptr = unsafe { data.as_ptr().add(off) };
            let mut sink: u8 = 0;
            if rx_drain {
                unsafe {
                    crate::dma::start(
                        rx_ch,
                        crate::dma::DmaConfig {
                            direction: crate::dma::Direction::PeripheralToMemory,
                            periph_addr,
                            memory_addr: (&mut sink as *mut u8) as u32,
                            len: n as u16,
                            periph_width: crate::dma::Width::Byte,
                            memory_width: crate::dma::Width::Byte,
                            periph_inc: false,
                            memory_inc: false,
                            subperi,
                        },
                    )?;
                }
            }
            unsafe {
                crate::dma::start(
                    tx_ch,
                    crate::dma::DmaConfig {
                        direction: crate::dma::Direction::MemoryToPeripheral,
                        periph_addr,
                        memory_addr: ptr as u32,
                        len: n as u16,
                        periph_width: crate::dma::Width::Byte,
                        memory_width: crate::dma::Width::Byte,
                        periph_inc: false,
                        memory_inc: true,
                        subperi,
                    },
                )?;
            }
            if rx_drain {
                self.regs.ctl1().modify(|_, w| w.dmaren().set_bit().dmaten().set_bit());
            } else {
                self.regs.ctl1().modify(|_, w| w.dmaten().set_bit());
            }
            let res = crate::dma::wait(tx_ch);
            if rx_drain {
                let _ = crate::dma::wait(rx_ch);
            }
            while self.regs.stat().read().trans().bit_is_set() {}
            self.regs
                .ctl1()
                .modify(|_, w| w.dmaren().clear_bit().dmaten().clear_bit());
            while self.regs.stat().read().rbne().bit_is_set() {
                let _ = self.regs.data().read().data().bits();
            }
            let _ = self.regs.stat().read().bits();
            let _ = self.regs.data().read().bits();
            res?;
            off += n;
        }
        Ok(())
    }

    /// Async (DMA IRQ) write of `data` (SRAM). Falls back to CPU for flash.
    #[cfg(feature = "dma-irq")]
    pub async fn write_dma(
        &mut self,
        tx_ch: u8,
        rx_ch: u8,
        subperi: u8,
        data: &[u8],
    ) -> Result<(), crate::dma::DmaError> {
        if data.is_empty() {
            return Ok(());
        }
        let periph_addr = (&*self.regs as *const pac::spi::RegisterBlock as u32) + 0x0C;
        let mut off = 0usize;
        while off < data.len() {
            let n = core::cmp::min(data.len() - off, u16::MAX as usize);
            let ptr = unsafe { data.as_ptr().add(off) };
            let mut sink: u8 = 0;
            unsafe {
                crate::dma::start(
                    rx_ch,
                    crate::dma::DmaConfig {
                        direction: crate::dma::Direction::PeripheralToMemory,
                        periph_addr,
                        memory_addr: (&mut sink as *mut u8) as u32,
                        len: n as u16,
                        periph_width: crate::dma::Width::Byte,
                        memory_width: crate::dma::Width::Byte,
                        periph_inc: false,
                        memory_inc: false,
                        subperi,
                    },
                )?;
                crate::dma::start(
                    tx_ch,
                    crate::dma::DmaConfig {
                        direction: crate::dma::Direction::MemoryToPeripheral,
                        periph_addr,
                        memory_addr: ptr as u32,
                        len: n as u16,
                        periph_width: crate::dma::Width::Byte,
                        memory_width: crate::dma::Width::Byte,
                        periph_inc: false,
                        memory_inc: true,
                        subperi,
                    },
                )?;
            }
            self.regs.ctl1().modify(|_, w| w.dmaren().set_bit().dmaten().set_bit());
            let rtx = crate::dma::wait_async(tx_ch).await;
            let _ = crate::dma::wait_async(rx_ch).await;
            while self.regs.stat().read().trans().bit_is_set() {}
            self.regs
                .ctl1()
                .modify(|_, w| w.dmaren().clear_bit().dmaten().clear_bit());
            while self.regs.stat().read().rbne().bit_is_set() {
                let _ = self.regs.data().read().data().bits();
            }
            let _ = self.regs.stat().read().bits();
            let _ = self.regs.data().read().bits();
            rtx?;
            off += n;
        }
        Ok(())
    }

    /// Async (DMA IRQ) full-duplex transfer (SRAM buffers).
    #[cfg(feature = "dma-irq")]
    pub async fn transfer_dma(
        &mut self,
        tx_ch: u8,
        rx_ch: u8,
        subperi: u8,
        tx: &[u8],
        rx: &mut [u8],
    ) -> Result<(), crate::dma::DmaError> {
        if tx.len() != rx.len() {
            for (t, r) in tx.iter().zip(rx.iter_mut()) {
                *r = self.transfer_byte_blocking(*t);
            }
            return Ok(());
        }
        if tx.is_empty() {
            return Ok(());
        }
        let tx_ptr = tx.as_ptr() as u32;
        let rx_ptr = rx.as_ptr() as u32;
        let in_sram = (0x2000_0000..0x2005_0000).contains(&tx_ptr) && (0x2000_0000..0x2005_0000).contains(&rx_ptr);
        if !in_sram {
            for (t, r) in tx.iter().zip(rx.iter_mut()) {
                *r = self.transfer_byte_blocking(*t);
            }
            return Ok(());
        }
        let periph_addr = (&*self.regs as *const pac::spi::RegisterBlock as u32) + 0x0C;
        let mut off = 0usize;
        while off < tx.len() {
            let n = core::cmp::min(tx.len() - off, u16::MAX as usize);
            unsafe {
                crate::dma::start(
                    rx_ch,
                    crate::dma::DmaConfig {
                        direction: crate::dma::Direction::PeripheralToMemory,
                        periph_addr,
                        memory_addr: rx.as_mut_ptr().add(off) as u32,
                        len: n as u16,
                        periph_width: crate::dma::Width::Byte,
                        memory_width: crate::dma::Width::Byte,
                        periph_inc: false,
                        memory_inc: true,
                        subperi,
                    },
                )?;
                crate::dma::start(
                    tx_ch,
                    crate::dma::DmaConfig {
                        direction: crate::dma::Direction::MemoryToPeripheral,
                        periph_addr,
                        memory_addr: tx.as_ptr().add(off) as u32,
                        len: n as u16,
                        periph_width: crate::dma::Width::Byte,
                        memory_width: crate::dma::Width::Byte,
                        periph_inc: false,
                        memory_inc: true,
                        subperi,
                    },
                )?;
            }
            self.regs.ctl1().modify(|_, w| w.dmaren().set_bit().dmaten().set_bit());
            let rtx = crate::dma::wait_async(tx_ch).await;
            let rrx = crate::dma::wait_async(rx_ch).await;
            while self.regs.stat().read().trans().bit_is_set() {}
            self.regs
                .ctl1()
                .modify(|_, w| w.dmaren().clear_bit().dmaten().clear_bit());
            let _ = self.regs.stat().read().bits();
            let _ = self.regs.data().read().bits();
            rtx?;
            rrx?;
            off += n;
        }
        Ok(())
    }

    /// Blocking full-duplex transfer using DMA (`tx_ch`/`rx_ch`/`subperi`).
    ///
    /// `tx`/`rx` must be the same length and in SRAM (DMA memory access).
    /// If either buffer is not SRAM, falls back to CPU byte-wise transfer.
    pub fn transfer_dma_blocking(
        &mut self,
        tx_ch: u8,
        rx_ch: u8,
        subperi: u8,
        tx: &[u8],
        rx: &mut [u8],
    ) -> Result<(), crate::dma::DmaError> {
        if tx.len() != rx.len() {
            for (t, r) in tx.iter().zip(rx.iter_mut()) {
                *r = self.transfer_byte_blocking(*t);
            }
            return Ok(());
        }
        if tx.is_empty() {
            return Ok(());
        }
        let tx_ptr = tx.as_ptr() as u32;
        let rx_ptr = rx.as_ptr() as u32;
        let in_sram = (0x2000_0000..0x2005_0000).contains(&tx_ptr) && (0x2000_0000..0x2005_0000).contains(&rx_ptr);
        if !in_sram {
            for (t, r) in tx.iter().zip(rx.iter_mut()) {
                *r = self.transfer_byte_blocking(*t);
            }
            return Ok(());
        }
        let periph_addr = (&*self.regs as *const pac::spi::RegisterBlock as u32) + 0x0C;
        let mut off = 0usize;
        while off < tx.len() {
            let n = core::cmp::min(tx.len() - off, u16::MAX as usize);
            unsafe {
                crate::dma::start(
                    rx_ch,
                    crate::dma::DmaConfig {
                        direction: crate::dma::Direction::PeripheralToMemory,
                        periph_addr,
                        memory_addr: rx.as_mut_ptr().add(off) as u32,
                        len: n as u16,
                        periph_width: crate::dma::Width::Byte,
                        memory_width: crate::dma::Width::Byte,
                        periph_inc: false,
                        memory_inc: true,
                        subperi,
                    },
                )?;
                crate::dma::start(
                    tx_ch,
                    crate::dma::DmaConfig {
                        direction: crate::dma::Direction::MemoryToPeripheral,
                        periph_addr,
                        memory_addr: tx.as_ptr().add(off) as u32,
                        len: n as u16,
                        periph_width: crate::dma::Width::Byte,
                        memory_width: crate::dma::Width::Byte,
                        periph_inc: false,
                        memory_inc: true,
                        subperi,
                    },
                )?;
            }
            self.regs.ctl1().modify(|_, w| w.dmaren().set_bit().dmaten().set_bit());
            let rtx = crate::dma::wait(tx_ch);
            let rrx = crate::dma::wait(rx_ch);
            while self.regs.stat().read().trans().bit_is_set() {}
            self.regs
                .ctl1()
                .modify(|_, w| w.dmaren().clear_bit().dmaten().clear_bit());
            let _ = self.regs.stat().read().bits();
            let _ = self.regs.data().read().bits();
            rtx?;
            rrx?;
            off += n;
        }
        Ok(())
    }

    fn transfer_blocking(&mut self, read: &mut [u8], write: &[u8]) {
        debug_assert_eq!(read.len(), write.len());
        if let Some((tx_ch, rx_ch, subperi)) = self.dma {
            if self.transfer_dma_blocking(tx_ch, rx_ch, subperi, write, read).is_ok() {
                return;
            }
        }
        for (rx, &tx) in read.iter_mut().zip(write.iter()) {
            *rx = self.transfer_byte_blocking(tx);
        }
    }

    fn read_blocking(&mut self, buf: &mut [u8]) {
        for slot in buf.iter_mut() {
            *slot = self.transfer_byte_blocking(0xFF);
        }
    }

    fn write_blocking(&mut self, buf: &[u8]) {
        if let Some((tx_ch, rx_ch, subperi)) = self.dma {
            let ptr = buf.as_ptr() as u32;
            let in_sram = ptr >= 0x2000_0000 && ptr < 0x2005_0000;
            if in_sram && self.write_dma_blocking_rx(tx_ch, rx_ch, subperi, true, buf).is_ok() {
                return;
            }
            // Flash-resident buffers are not DMA-readable on this MCU; fall back to CPU.
            if !in_sram {
                for &tx in buf {
                    let _ = self.transfer_byte_blocking(tx);
                }
                return;
            }
            // DMA failed for SRAM buffer: fall back.
        }
        for &tx in buf {
            let _ = self.transfer_byte_blocking(tx);
        }
    }

    fn flush_blocking(&mut self) {
        while self.regs.stat().read().trans().bit_is_set() {}
    }
}

impl embedded_hal::spi::ErrorType for Spi {
    type Error = Infallible;
}

impl embedded_hal::spi::SpiBus<u8> for Spi {
    fn transfer(&mut self, read: &mut [u8], write: &[u8]) -> Result<(), Infallible> {
        self.transfer_blocking(read, write);
        Ok(())
    }

    fn transfer_in_place(&mut self, buf: &mut [u8]) -> Result<(), Infallible> {
        for byte in buf.iter_mut() {
            *byte = self.transfer_byte_blocking(*byte);
        }
        Ok(())
    }

    fn read(&mut self, buf: &mut [u8]) -> Result<(), Infallible> {
        self.read_blocking(buf);
        Ok(())
    }

    fn write(&mut self, buf: &[u8]) -> Result<(), Infallible> {
        self.write_blocking(buf);
        Ok(())
    }

    fn flush(&mut self) -> Result<(), Infallible> {
        self.flush_blocking();
        Ok(())
    }
}

/// Async bus: uses DMA IRQ when `dma-irq` + `with_tx_dma` are configured
/// (SRAM buffers); falls back to cooperative CPU transfer otherwise.
impl embedded_hal_async::spi::SpiBus<u8> for Spi {
    async fn transfer(&mut self, read: &mut [u8], write: &[u8]) -> Result<(), Infallible> {
        #[cfg(feature = "dma-irq")]
        if let Some((tx_ch, rx_ch, subperi)) = self.dma {
            if self.transfer_dma(tx_ch, rx_ch, subperi, write, read).await.is_ok() {
                return Ok(());
            }
        }
        self.transfer_blocking(read, write);
        Ok(())
    }

    async fn transfer_in_place(&mut self, buf: &mut [u8]) -> Result<(), Infallible> {
        for byte in buf.iter_mut() {
            *byte = self.transfer_byte_blocking(*byte);
        }
        Ok(())
    }

    async fn read(&mut self, buf: &mut [u8]) -> Result<(), Infallible> {
        for slot in buf.iter_mut() {
            *slot = self.transfer_byte_blocking(0xFF);
        }
        Ok(())
    }

    async fn write(&mut self, buf: &[u8]) -> Result<(), Infallible> {
        // Use the validated blocking-DMA path (IRQ-wait variant still has a
        // color/ordering issue on ST7789V SPI bursts; keep DMA, avoid busy-risk
        // by keeping chunks contiguous). Flash buffers fall back to CPU inside.
        self.write_blocking(buf);
        Ok(())
    }

    async fn flush(&mut self) -> Result<(), Infallible> {
        self.flush_blocking();
        Ok(())
    }
}

/// An exclusive SPI device: a bus plus its chip-select pin (asserted
/// for the whole transaction). Mirrors the CH32 HAL's `ExclusiveDevice`.
pub struct ExclusiveDevice<BUS, CS> {
    bus: BUS,
    cs: CS,
}

impl<BUS, CS> ExclusiveDevice<BUS, CS> {
    /// Creates a device from a bus and its (active-low) chip-select pin.
    pub fn new(bus: BUS, cs: CS) -> Self {
        Self { bus, cs }
    }
}

impl<BUS, CS> embedded_hal::spi::ErrorType for ExclusiveDevice<BUS, CS>
where
    BUS: embedded_hal::spi::ErrorType,
{
    type Error = BUS::Error;
}

/// Rough busy-wait for `DelayNs` operations (~8 ns per iteration at
/// any clock in the 8-32 MHz range; precision is not critical for
/// display reset timings).
fn delay_ns_spin(ns: u32) {
    for _ in 0..ns / 8 {
        core::hint::spin_loop();
    }
}

impl<BUS, CS> embedded_hal::spi::SpiDevice<u8> for ExclusiveDevice<BUS, CS>
where
    BUS: embedded_hal::spi::SpiBus<u8>,
    CS: OutputPin,
{
    fn transaction(&mut self, operations: &mut [embedded_hal::spi::Operation<'_, u8>]) -> Result<(), Self::Error> {
        let _ = self.cs.set_low();
        let mut result = Ok(());
        for op in operations.iter_mut() {
            result = match op {
                embedded_hal::spi::Operation::Read(buf) => self.bus.read(buf),
                embedded_hal::spi::Operation::Write(buf) => self.bus.write(buf),
                embedded_hal::spi::Operation::Transfer(read, write) => self.bus.transfer(read, write),
                embedded_hal::spi::Operation::TransferInPlace(buf) => self.bus.transfer_in_place(buf),
                embedded_hal::spi::Operation::DelayNs(ns) => {
                    delay_ns_spin(*ns);
                    Ok(())
                }
            };
            if result.is_err() {
                break;
            }
        }
        let _ = self.cs.set_high();
        result
    }
}

impl<BUS, CS> embedded_hal_async::spi::SpiDevice<u8> for ExclusiveDevice<BUS, CS>
where
    BUS: embedded_hal_async::spi::SpiBus<u8>,
    CS: OutputPin,
{
    async fn transaction(
        &mut self,
        operations: &mut [embedded_hal::spi::Operation<'_, u8>],
    ) -> Result<(), Self::Error> {
        let _ = self.cs.set_low();
        let mut result = Ok(());
        for op in operations.iter_mut() {
            result = match op {
                embedded_hal::spi::Operation::Read(buf) => self.bus.read(buf).await,
                embedded_hal::spi::Operation::Write(buf) => self.bus.write(buf).await,
                embedded_hal::spi::Operation::Transfer(read, write) => self.bus.transfer(read, write).await,
                embedded_hal::spi::Operation::TransferInPlace(buf) => self.bus.transfer_in_place(buf).await,
                embedded_hal::spi::Operation::DelayNs(ns) => {
                    delay_ns_spin(*ns);
                    Ok(())
                }
            };
            if result.is_err() {
                break;
            }
        }
        let _ = self.cs.set_high();
        result
    }
}

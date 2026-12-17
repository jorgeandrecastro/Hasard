//! SPI driver for the BL616 (controller `SPI0`).
//!
//! Master mode, mode 0 timing, 8-bit frames, MSB first, polled FIFOs. The
//! clock is derived from XCLK with the SDK divisor formula
//! (`(xclk / 2 * 10 / freq + 5) / 10 - 1`). On the BL616DK, `SPI0` uses
//! GPIO3 (SCLK), GPIO1 (MOSI) and GPIO0 (MISO); the chip-select pad
//! (GPIO2) is driven by this driver through [`Spi0::select`] /
//! [`Spi0::deselect`].
//!
//! Blocking only for now; the `i2c`/`uart` drivers are the reference for
//! interrupt-driven transfers.

use core::fmt;

use crate::pac;
use crate::time::Hertz;

/// Pad function select value for the SPI0 peripheral on BL616.
const FUNC_SPI: u8 = 1;
/// BL616DK default pins for `SPI0`.
pub const SPI0_SCLK_PIN: u8 = 3;
pub const SPI0_MOSI_PIN: u8 = 1;
pub const SPI0_MISO_PIN: u8 = 0;
pub const SPI0_CS_PIN: u8 = 2;

/// SPI configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Config {
    /// SPI clock frequency. Default: 1 MHz.
    pub frequency: u32,
    /// Actual, already-running XCLK frequency. No default.
    pub xclk: Hertz,
    /// SCLK pad. Default: GPIO3 (BL616DK).
    pub sclk_pin: u8,
    /// MOSI pad. Default: GPIO1 (BL616DK).
    pub mosi_pin: u8,
    /// MISO pad. Default: GPIO0 (BL616DK).
    pub miso_pin: u8,
    /// Chip-select pad, driven by the driver. Default: GPIO2 (BL616DK).
    pub cs_pin: u8,
}

impl Config {
    /// Default configuration for a given XCLK frequency (usable in `const`).
    pub const fn new(xclk: Hertz) -> Self {
        Self {
            frequency: 1_000_000,
            xclk,
            sclk_pin: SPI0_SCLK_PIN,
            mosi_pin: SPI0_MOSI_PIN,
            miso_pin: SPI0_MISO_PIN,
            cs_pin: SPI0_CS_PIN,
        }
    }

    /// Sets the SCLK/MOSI/MISO/CS pads.
    #[must_use]
    pub const fn pins(mut self, sclk_pin: u8, mosi_pin: u8, miso_pin: u8, cs_pin: u8) -> Self {
        self.sclk_pin = sclk_pin;
        self.mosi_pin = mosi_pin;
        self.miso_pin = miso_pin;
        self.cs_pin = cs_pin;
        self
    }

    /// Sets the SPI clock frequency.
    #[must_use]
    pub const fn frequency(mut self, frequency: u32) -> Self {
        self.frequency = frequency;
        self
    }
}

/// SPI errors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// Clock frequency cannot be represented by the 8-bit divisor.
    InvalidArgument,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidArgument => f.write_str("invalid argument"),
        }
    }
}

impl embedded_hal::spi::Error for Error {
    fn kind(&self) -> embedded_hal::spi::ErrorKind {
        embedded_hal::spi::ErrorKind::Other
    }
}

/// Computes the SPI clock divisor (SDK formula, rounded, clamped).
fn divisor(xclk: u32, frequency: u32) -> Result<u8, Error> {
    if frequency == 0 || xclk == 0 {
        return Err(Error::InvalidArgument);
    }
    let div = (u64::from(xclk) / 2 * 10 / u64::from(frequency) + 5) / 10;
    let div = div.saturating_sub(1);
    if div > 0xFF {
        return Err(Error::InvalidArgument);
    }
    Ok(div as u8)
}

/// SPI0 together with the GLB registers used for its clock and pins.
pub struct Spi0 {
    spi: pac::Spi0,
    cs_pin: u8,
}

/// Routes SCLK/MOSI/MISO pads to SPI0 and configures the CS pad as a
/// software GPIO output (deselected).
fn configure_pins(glb: &pac::Glb, config: &Config) {
    let _ = glb;
    crate::gpio::configure_peripheral(config.sclk_pin, u32::from(FUNC_SPI));
    crate::gpio::configure_peripheral(config.mosi_pin, u32::from(FUNC_SPI));
    crate::gpio::configure_peripheral(config.miso_pin, u32::from(FUNC_SPI));
    crate::gpio::configure_output(config.cs_pin, true);
}

impl Spi0 {
    /// Configures SPI0 as a master on the BL616DK pins.
    pub fn new(spi: pac::Spi0, glb: pac::Glb, config: Config) -> Result<Self, Error> {
        let div = divisor(config.xclk.0, config.frequency)?;
        let this = Self {
            spi,
            cs_pin: config.cs_pin,
        };
        configure_pins(&glb, &config);
        this.configure(glb, div);
        Ok(this)
    }

    /// Pulls chip select low (device selected).
    pub fn select(&mut self) {
        crate::gpio::set_output(self.cs_pin, false);
    }

    /// Releases chip select.
    pub fn deselect(&mut self) {
        crate::gpio::set_output(self.cs_pin, true);
    }

    /// Programs the controller: clock, master mode, timing, 8-bit frames.
    fn configure(&self, glb: pac::Glb, div: u8) {
        let spi = &self.spi;

        glb.cgen_cfg1()
            .modify(|_, w| w.cgen_s1a_spi().set_bit());
        glb.spi_cfg0().modify(|_, w| unsafe {
            w.spi_clk_en().clear_bit();
            w.spi_clk_sel().clear_bit();
            w.spi_clk_div().bits(0);
            w.spi_clk_en().set_bit()
        });
        glb.glb_parm_cfg0()
            .modify(|_, w| w.reg_spi_0_master_mode().set_bit());

        // Timing: the same divider for all phases (SDK `bflb_spi_init`).
        spi.period_control().write(|w| unsafe {
            w.spi_cr_spi_prd_s().bits(div);
            w.spi_cr_spi_prd_p().bits(div);
            w.spi_cr_spi_prd_d_ph_0().bits(div);
            w.spi_cr_spi_prd_d_ph_1().bits(div)
        });
        spi.period_interval()
            .write(|w| unsafe { w.spi_cr_spi_prd_i().bits(div) });

        // Mode 0 (the SDK sets PH for mode 0), 8-bit frames, MSB first,
        // master, no deglitch, no continuous mode.
        spi.config().write(|w| unsafe {
            w.spi_cr_spi_m_en().set_bit();
            w.spi_cr_spi_s_en().clear_bit();
            w.spi_cr_spi_frame_size().bits(7);
            w.spi_cr_spi_sclk_pol().clear_bit();
            w.spi_cr_spi_sclk_ph().set_bit();
            w.spi_cr_spi_bit_inv().clear_bit();
            w.spi_cr_spi_byte_inv().clear_bit();
            w.spi_cr_spi_deg_en().clear_bit();
            w.spi_cr_spi_m_cont_en().clear_bit();
            w.spi_cr_spi_rxd_ignr_en().clear_bit()
        });

        spi.fifo_config_0()
            .write(|w| w.spi_tx_fifo_clr().set_bit().spi_rx_fifo_clr().set_bit());
        spi.fifo_config_1().write(|w| unsafe {
            w.spi_tx_fifo_th().bits(0);
            w.spi_rx_fifo_th().bits(0)
        });
        spi.interrupt_state()
            .write(|w| unsafe { w.bits(u32::MAX) });
    }

    /// Sends bytes and waits for the bus to drain (received bytes are
    /// discarded).
    pub fn write_blocking(&mut self, data: &[u8]) {
        for &byte in data {
            while self.spi.fifo_config_1().read().spi_tx_fifo_cnt().bits() == 0 {
                core::hint::spin_loop();
            }
            self.spi
                .data_write()
                .write(|w| unsafe { w.spi_fifo_wdata().bits(u32::from(byte)) });
        }
        self.flush_blocking();
    }

    /// Full-duplex transfer: writes `write` (padded with 0xFF) while
    /// capturing the received bytes into `read`.
    pub fn transfer_blocking(&mut self, read: &mut [u8], write: &[u8]) {
        let len = read.len().max(write.len());
        for i in 0..len {
            let tx = write.get(i).copied().unwrap_or(0xFF);
            while self.spi.fifo_config_1().read().spi_tx_fifo_cnt().bits() == 0 {
                core::hint::spin_loop();
            }
            self.spi
                .data_write()
                .write(|w| unsafe { w.spi_fifo_wdata().bits(u32::from(tx)) });
            while self.spi.fifo_config_1().read().spi_rx_fifo_cnt().bits() == 0 {
                core::hint::spin_loop();
            }
            let rx = self.spi.data_read().read().spi_fifo_rdata().bits() as u8;
            if let Some(slot) = read.get_mut(i) {
                *slot = rx;
            }
        }
    }

    /// Waits for the bus to go idle and drains the RX FIFO.
    pub fn flush_blocking(&mut self) {
        while self
            .spi
            .bus_busy()
            .read()
            .spi_sts_spi_bus_busy()
            .bit_is_set()
        {
            core::hint::spin_loop();
        }
        while self.spi.fifo_config_1().read().spi_rx_fifo_cnt().bits() != 0 {
            let _ = self.spi.data_read().read().spi_fifo_rdata().bits();
        }
    }
}

impl Spi0 {
    /// Full-duplex single byte: writes `tx`, returns the received byte.
    fn xfer_byte(&mut self, tx: u8) -> u8 {
        while self.spi.fifo_config_1().read().spi_tx_fifo_cnt().bits() == 0 {
            core::hint::spin_loop();
        }
        self.spi
            .data_write()
            .write(|w| unsafe { w.spi_fifo_wdata().bits(u32::from(tx)) });
        while self.spi.fifo_config_1().read().spi_rx_fifo_cnt().bits() == 0 {
            core::hint::spin_loop();
        }
        self.spi.data_read().read().spi_fifo_rdata().bits() as u8
    }
}

/// Async SPI device over our own chip-select pad: each transaction drives
/// CS low, runs the operations with the polled FIFO engine, then releases
/// CS. The operations never yield (the FIFO engine is fast compared to the
/// SPI clock), so this fits both the executor and plain `block_on`.
impl embedded_hal_async::spi::SpiDevice<u8> for Spi0 {
    async fn transaction(
        &mut self,
        operations: &mut [embedded_hal::spi::Operation<'_, u8>],
    ) -> Result<(), Self::Error> {
        self.select();
        for operation in operations {
            match operation {
                embedded_hal::spi::Operation::Read(buf) => {
                    for word in buf.iter_mut() {
                        *word = self.xfer_byte(0xFF);
                    }
                }
                embedded_hal::spi::Operation::Write(buf) => {
                    for &word in buf.iter() {
                        let _ = self.xfer_byte(word);
                    }
                }
                embedded_hal::spi::Operation::Transfer(read, write) => {
                    for (i, slot) in read.iter_mut().enumerate() {
                        let tx = write.get(i).copied().unwrap_or(0xFF);
                        *slot = self.xfer_byte(tx);
                    }
                }
                embedded_hal::spi::Operation::TransferInPlace(buf) => {
                    for word in buf.iter_mut() {
                        *word = self.xfer_byte(*word);
                    }
                }
                embedded_hal::spi::Operation::DelayNs(ns) => {
                    let start = unsafe { pac::Timer::steal() }
                        .timer_tcr0()
                        .read()
                        .timer_tcr0_cnt()
                        .bits();
                    let ticks = (*ns).div_ceil(1_000);
                    while unsafe { pac::Timer::steal() }
                        .timer_tcr0()
                        .read()
                        .timer_tcr0_cnt()
                        .bits()
                        .wrapping_sub(start)
                        < ticks
                    {
                        core::hint::spin_loop();
                    }
                }
            }
        }
        self.flush_blocking();
        self.deselect();
        Ok(())
    }
}

impl embedded_hal::spi::ErrorType for Spi0 {
    type Error = Error;
}

impl embedded_hal::spi::SpiBus<u8> for Spi0 {
    fn transfer(&mut self, read: &mut [u8], write: &[u8]) -> Result<(), Self::Error> {
        self.transfer_blocking(read, write);
        Ok(())
    }

    fn transfer_in_place(&mut self, words: &mut [u8]) -> Result<(), Self::Error> {
        for word in words.iter_mut() {
            let tx = *word;
            while self.spi.fifo_config_1().read().spi_tx_fifo_cnt().bits() == 0 {
                core::hint::spin_loop();
            }
            self.spi
                .data_write()
                .write(|w| unsafe { w.spi_fifo_wdata().bits(u32::from(tx)) });
            while self.spi.fifo_config_1().read().spi_rx_fifo_cnt().bits() == 0 {
                core::hint::spin_loop();
            }
            *word = self.spi.data_read().read().spi_fifo_rdata().bits() as u8;
        }
        Ok(())
    }

    fn read(&mut self, words: &mut [u8]) -> Result<(), Self::Error> {
        let len = words.len();
        let sink = [0xFFu8; 64];
        let mut done = 0;
        while done < len {
            let n = (len - done).min(sink.len());
            self.transfer_blocking(&mut words[done..done + n], &sink[..n]);
            done += n;
        }
        Ok(())
    }

    fn write(&mut self, words: &[u8]) -> Result<(), Self::Error> {
        self.write_blocking(words);
        Ok(())
    }

    fn flush(&mut self) -> Result<(), Self::Error> {
        self.flush_blocking();
        Ok(())
    }
}

/// Bit-banged SPI device (mode 0, MSB first) on any GPIO pads.
///
/// Useful when the hardware SPI0 signals are not routed to the pads your
/// board exposes. Speed is a few MHz at most - enough for displays with
/// partial updates. Write-only: reads return 0.
pub struct SoftSpi {
    sclk: crate::gpio::Output,
    mosi: crate::gpio::Output,
    cs: crate::gpio::Output,
}

impl SoftSpi {
    /// Configures `sclk_pin` and `mosi_pin` as outputs (idle low) and
    /// `cs_pin` as an output held high (deselected).
    pub fn new(sclk_pin: u8, mosi_pin: u8, cs_pin: u8) -> Self {
        Self {
            sclk: crate::gpio::Output::new(sclk_pin, false),
            mosi: crate::gpio::Output::new(mosi_pin, false),
            cs: crate::gpio::Output::new(cs_pin, true),
        }
    }

    fn xfer_byte(&mut self, tx: u8) -> u8 {
        for bit in (0..8).rev() {
            let _ = self.sclk.set_low();
            if (tx >> bit) & 1 != 0 {
                let _ = self.mosi.set_high();
            } else {
                let _ = self.mosi.set_low();
            }
            let _ = self.sclk.set_high();
        }
        0
    }
}

impl embedded_hal::spi::ErrorType for SoftSpi {
    type Error = Error;
}

/// Async SPI device over [`SoftSpi`] for drivers that require the async
/// trait (e.g. display controllers). Operations run to completion inline.
impl embedded_hal_async::spi::SpiDevice<u8> for SoftSpi {
    async fn transaction(
        &mut self,
        operations: &mut [embedded_hal::spi::Operation<'_, u8>],
    ) -> Result<(), Self::Error> {
        let _ = self.cs.set_low();
        for operation in operations {
            match operation {
                embedded_hal::spi::Operation::Read(buf) => {
                    for word in buf.iter_mut() {
                        *word = self.xfer_byte(0xFF);
                    }
                }
                embedded_hal::spi::Operation::Write(buf) => {
                    for &word in buf.iter() {
                        let _ = self.xfer_byte(word);
                    }
                }
                embedded_hal::spi::Operation::Transfer(read, write) => {
                    for (i, slot) in read.iter_mut().enumerate() {
                        *slot = self.xfer_byte(write.get(i).copied().unwrap_or(0xFF));
                    }
                }
                embedded_hal::spi::Operation::TransferInPlace(buf) => {
                    for word in buf.iter_mut() {
                        *word = self.xfer_byte(*word);
                    }
                }
                embedded_hal::spi::Operation::DelayNs(ns) => {
                    let start = unsafe { pac::Timer::steal() }
                        .timer_tcr0()
                        .read()
                        .timer_tcr0_cnt()
                        .bits();
                    let ticks = (*ns).div_ceil(1_000);
                    while unsafe { pac::Timer::steal() }
                        .timer_tcr0()
                        .read()
                        .timer_tcr0_cnt()
                        .bits()
                        .wrapping_sub(start)
                        < ticks
                    {
                        core::hint::spin_loop();
                    }
                }
            }
        }
        let _ = self.cs.set_high();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divisor_matches_sdk_formula() {
        // 40 MHz / 2 / 1 MHz = 20 -> minus 1 = 19
        assert_eq!(divisor(40_000_000, 1_000_000), Ok(19));
        // 40 MHz / 2 / 6 MHz = 3.33 -> rounded 3 -> minus 1 = 2
        assert_eq!(divisor(40_000_000, 6_000_000), Ok(2));
        assert_eq!(divisor(40_000_000, 0), Err(Error::InvalidArgument));
        assert_eq!(divisor(0, 1_000_000), Err(Error::InvalidArgument));
        assert_eq!(divisor(40_000_000, 100), Err(Error::InvalidArgument));
    }
}

//! SPI2 master driver for ESP32-C3.
//!
//! CPU-controlled, 1-bit, full-duplex SPI.
//! The driver uses the GPIO matrix and software chip-select.
//!
//! Only one Spi2 instance may exist at a time.
//!
//! Transfers are split into chunks of at most 64 bytes.

use core::fmt;
use core::future::poll_fn;
use core::hint::spin_loop;
use core::task::Poll;

use crate::pac;

const MAX_PIN: u8 = 21;
const FIFO_LEN: usize = 64;
const SPIN_BUDGET: usize = 2_000_000;

// ESP32-C3 GPIO matrix signal indices.
const SIG_FSPICLK: u8 = 63;
const SIG_FSPIQ: u8 = 64;
const SIG_FSPID: u8 = 65;

// GP-SPI2 register offsets.
const REG_CMD: usize = 0x0000;
const REG_CLOCK: usize = 0x000C;
const REG_USER: usize = 0x0010;
const REG_MS_DLEN: usize = 0x001C;
const REG_MISC: usize = 0x0020;
const REG_CLK_GATE: usize = 0x00E8;
const REG_W0: usize = 0x0098;

const CMD_USR: u32 = 1 << 24;
const CMD_UPDATE: u32 = 1 << 23;

const USER_DOUTDIN: u32 = 1 << 0;
const USER_CK_OUT_EDGE: u32 = 1 << 9;
const USER_MOSI: u32 = 1 << 27;
const USER_MISO: u32 = 1 << 28;

const MISC_CK_IDLE_EDGE: u32 = 1 << 29;
const MISC_DISABLE_ALL_CS: u32 = 0x3F;

const CLK_GATE_ENABLE_MASTER: u32 = (1 << 0) | (1 << 1) | (1 << 2);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Mode {
    Mode0,
    Mode1,
    Mode2,
    Mode3,
}

impl Mode {
    const fn polarity_phase(self) -> (bool, bool) {
        match self {
            Self::Mode0 => (false, false),
            Self::Mode1 => (false, true),
            Self::Mode2 => (true, true),
            Self::Mode3 => (true, false),
        }
    }
}

/// SPI configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Config {
    pub frequency: u32,
    pub mode: Mode,
}

impl Config {
    pub const fn new() -> Self {
        Self {
            frequency: 1_000_000,
            mode: Mode::Mode0,
        }
    }

    #[must_use]
    pub const fn frequency(mut self, hz: u32) -> Self {
        self.frequency = hz;
        self
    }

    #[must_use]
    pub const fn mode(mut self, mode: Mode) -> Self {
        self.mode = mode;
        self
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::new()
    }
}

/// SPI driver errors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Error {
    InvalidArgument,
    Timeout,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidArgument => "invalid SPI argument",
            Self::Timeout => "SPI operation timed out",
        })
    }
}

impl core::error::Error for Error {}

impl embedded_hal_1::spi::Error for Error {
    fn kind(&self) -> embedded_hal_1::spi::ErrorKind {
        embedded_hal_1::spi::ErrorKind::Other
    }
}

fn base() -> *mut u8 {
    pac::SPI2::ptr() as *mut u8
}

/// Reads a 32-bit GP-SPI2 register.
#[inline]
fn read_reg(offset: usize) -> u32 {
    unsafe {
        core::ptr::read_volatile(base().add(offset).cast::<u32>())
    }
}

/// Writes a 32-bit GP-SPI2 register.
#[inline]
fn write_reg(offset: usize, value: u32) {
    unsafe {
        core::ptr::write_volatile(base().add(offset).cast::<u32>(), value);
    }
}

fn is_busy() -> bool {
    read_reg(REG_CMD) & CMD_USR != 0
}

fn wait_idle_blocking() -> Result<(), Error> {
    for _ in 0..SPIN_BUDGET {
        if !is_busy() {
            return Ok(());
        }
        spin_loop();
    }

    Err(Error::Timeout)
}

async fn wait_idle_async() -> Result<(), Error> {
    let mut polls = 0usize;

    poll_fn(|cx| {
        if !is_busy() {
            return Poll::Ready(Ok(()));
        }

        polls += 1;

        if polls >= SPIN_BUDGET {
            return Poll::Ready(Err(Error::Timeout));
        }

        cx.waker().wake_by_ref();
        Poll::Pending
    })
    .await
}

/// Latches the APB-domain configuration registers (USER, MISC, CLOCK,
/// MS_DLEN, ...) into the SPI module clock domain.
fn sync_registers() -> Result<(), Error> {
    write_reg(REG_CMD, CMD_UPDATE);

    for _ in 0..SPIN_BUDGET {
        if read_reg(REG_CMD) & CMD_UPDATE == 0 {
            return Ok(());
        }
        spin_loop();
    }

    Err(Error::Timeout)
}

/// Loads `tx` into the CPU buffer, latches the configuration and starts
/// the transfer.
///
/// `tx` must not be empty and must contain at most `FIFO_LEN` bytes.
/// The previous operation must have completed before calling this.
fn load_and_start(tx: &[u8]) -> Result<(), Error> {
    for word_index in 0..(FIFO_LEN / 4) {
        let mut bytes = [0u8; 4];

        for byte_index in 0..4 {
            let index = word_index * 4 + byte_index;
            if index < tx.len() {
                bytes[byte_index] = tx[index];
            }
        }

        write_reg(REG_W0 + word_index * 4, u32::from_le_bytes(bytes));
    }

    write_reg(REG_MS_DLEN, (tx.len() as u32 * 8) - 1);

    // MS_DLEN lives in the APB domain: it must be latched with
    // SPI_UPDATE before USR, otherwise the hardware keeps the old length.
    sync_registers()?;

    write_reg(REG_CMD, CMD_USR);

    Ok(())
}

fn configure_output_pin(pin: u8, signal: u8) {
    let io_mux = unsafe { pac::IO_MUX::steal() };
    let gpio = unsafe { pac::GPIO::steal() };

    io_mux.gpio(pin as usize).modify(|_, w| unsafe {
        w.mcu_sel().bits(1)
    });

    // Output enable is driven by the GPIO enable register (set below),
    // not by the peripheral.
    gpio.func_out_sel_cfg(pin as usize).write(|w| unsafe {
        w.out_sel().bits(signal);
        w.oen_sel().set_bit()
    });

    gpio.enable_w1ts().write(|w| unsafe {
        w.bits(1 << pin)
    });
}

fn configure_input_pin(pin: u8, signal: u8) {
    let io_mux = unsafe { pac::IO_MUX::steal() };
    let gpio = unsafe { pac::GPIO::steal() };

    io_mux.gpio(pin as usize).modify(|_, w| unsafe {
        w.mcu_sel().bits(1);
        w.fun_ie().set_bit()
    });

    gpio.enable_w1tc().write(|w| unsafe {
        w.bits(1 << pin)
    });

    gpio.func_in_sel_cfg(signal as usize).write(|w| unsafe {
        w.in_sel().bits(pin);
        w.sel().set_bit()
    });
}

/// ESP32-C3 GP-SPI2 master.
pub struct Spi2 {
    actual_frequency: u32,
}

impl Spi2 {
    /// Initializes GP-SPI2.
    ///
    /// `sclk`, `mosi`, and `miso` are GPIO numbers, not pin objects.
    ///
    /// Only one instance may exist at a time.
    pub fn new(
        sclk: u8,
        mosi: u8,
        miso: u8,
        config: Config,
    ) -> Result<Self, Error> {
        if sclk > MAX_PIN
            || mosi > MAX_PIN
            || miso > MAX_PIN
            || sclk == mosi
            || sclk == miso
            || mosi == miso
        {
            return Err(Error::InvalidArgument);
        }

        let divider = crate::spi_clock::calculate(
            crate::spi_clock::SOURCE_HZ,
            config.frequency,
        )
        .ok_or(Error::InvalidArgument)?;

        Self::enable_peripheral();

        configure_output_pin(sclk, SIG_FSPICLK);
        configure_output_pin(mosi, SIG_FSPID);
        configure_input_pin(miso, SIG_FSPIQ);

        let (cpol, cpha) = config.mode.polarity_phase();

        // Disable all hardware CS outputs: this implementation uses
        // a software-controlled CS pin at the device layer.
        let mut misc = MISC_DISABLE_ALL_CS;
        if cpol {
            misc |= MISC_CK_IDLE_EDGE;
        }

        write_reg(REG_MISC, misc);

        let mut user = USER_DOUTDIN | USER_MOSI | USER_MISO;
        if cpha {
            user |= USER_CK_OUT_EDGE;
        }

        write_reg(REG_USER, user);
        write_reg(REG_CLOCK, divider.register);

        sync_registers()?;

        Ok(Self {
            actual_frequency: divider.actual_hz,
        })
    }

    fn enable_peripheral() {
        let system = unsafe { pac::SYSTEM::steal() };

        system.perip_clk_en0().modify(|_, w| {
            w.spi2_clk_en().set_bit()
        });

        system.perip_rst_en0().modify(|_, w| {
            w.spi2_rst().set_bit()
        });

        system.perip_rst_en0().modify(|_, w| {
            w.spi2_rst().clear_bit()
        });

        let clk_gate = read_reg(REG_CLK_GATE);
        write_reg(REG_CLK_GATE, clk_gate | CLK_GATE_ENABLE_MASTER);
    }

    /// Returns the actual SPI clock frequency.
    pub const fn actual_frequency(&self) -> u32 {
        self.actual_frequency
    }

    /// Prepares and starts one full-duplex transaction.
    ///
    /// `tx` and `rx` must have the same length and contain at most 64 bytes.
    fn start_transfer(&mut self, tx: &[u8], rx: &mut [u8]) -> Result<(), Error> {
        if tx.len() != rx.len() || tx.len() > FIFO_LEN {
            return Err(Error::InvalidArgument);
        }

        if tx.is_empty() {
            return Ok(());
        }

        // The previous operation must have completed before touching
        // the shared CPU buffer.
        wait_idle_blocking()?;
        load_and_start(tx)
    }

    fn read_transfer(&self, rx: &mut [u8]) {
        for word_index in 0..rx.len().div_ceil(4) {
            let word = read_reg(REG_W0 + word_index * 4);
            let bytes = word.to_le_bytes();

            for (byte_index, byte) in bytes.iter().enumerate() {
                let index = word_index * 4 + byte_index;

                if index < rx.len() {
                    rx[index] = *byte;
                }
            }
        }
    }

    fn exchange_blocking(&mut self, tx: &[u8], rx: &mut [u8]) -> Result<(), Error> {
        self.start_transfer(tx, rx)?;

        if tx.is_empty() {
            return Ok(());
        }

        wait_idle_blocking()?;
        self.read_transfer(rx);

        Ok(())
    }

    async fn exchange_async(&mut self, tx: &[u8], rx: &mut [u8]) -> Result<(), Error> {
        if tx.len() != rx.len() || tx.len() > FIFO_LEN {
            return Err(Error::InvalidArgument);
        }

        if tx.is_empty() {
            return Ok(());
        }

        wait_idle_async().await?;
        load_and_start(tx)?;
        wait_idle_async().await?;
        self.read_transfer(rx);

        Ok(())
    }

    fn transfer_blocking(
        &mut self,
        read: &mut [u8],
        write: &[u8],
    ) -> Result<(), Error> {
        let total = read.len().max(write.len());
        let mut offset = 0;

        let mut tx = [0xFF; FIFO_LEN];
        let mut rx = [0u8; FIFO_LEN];

        while offset < total {
            let count = (total - offset).min(FIFO_LEN);
            tx.fill(0xFF);

            let write_count = write.len().saturating_sub(offset).min(count);
            if write_count > 0 {
                tx[..write_count]
                    .copy_from_slice(&write[offset..offset + write_count]);
            }

            self.exchange_blocking(&tx[..count], &mut rx[..count])?;

            let read_count = read.len().saturating_sub(offset).min(count);
            if read_count > 0 {
                read[offset..offset + read_count]
                    .copy_from_slice(&rx[..read_count]);
            }

            offset += count;
        }

        Ok(())
    }

    async fn transfer_async(
        &mut self,
        read: &mut [u8],
        write: &[u8],
    ) -> Result<(), Error> {
        let total = read.len().max(write.len());
        let mut offset = 0;

        let mut tx = [0xFF; FIFO_LEN];
        let mut rx = [0u8; FIFO_LEN];

        while offset < total {
            let count = (total - offset).min(FIFO_LEN);
            tx.fill(0xFF);

            let write_count = write.len().saturating_sub(offset).min(count);
            if write_count > 0 {
                tx[..write_count]
                    .copy_from_slice(&write[offset..offset + write_count]);
            }

            self.exchange_async(&tx[..count], &mut rx[..count]).await?;

            let read_count = read.len().saturating_sub(offset).min(count);
            if read_count > 0 {
                read[offset..offset + read_count]
                    .copy_from_slice(&rx[..read_count]);
            }

            offset += count;
        }

        Ok(())
    }

    fn transfer_in_place_blocking(&mut self, words: &mut [u8]) -> Result<(), Error> {
        let mut offset = 0;
        let mut tx = [0u8; FIFO_LEN];
        let mut rx = [0u8; FIFO_LEN];

        while offset < words.len() {
            let count = (words.len() - offset).min(FIFO_LEN);
            tx[..count].copy_from_slice(&words[offset..offset + count]);

            self.exchange_blocking(&tx[..count], &mut rx[..count])?;

            words[offset..offset + count].copy_from_slice(&rx[..count]);
            offset += count;
        }

        Ok(())
    }

    async fn transfer_in_place_async(&mut self, words: &mut [u8]) -> Result<(), Error> {
        let mut offset = 0;
        let mut tx = [0u8; FIFO_LEN];
        let mut rx = [0u8; FIFO_LEN];

        while offset < words.len() {
            let count = (words.len() - offset).min(FIFO_LEN);
            tx[..count].copy_from_slice(&words[offset..offset + count]);

            self.exchange_async(&tx[..count], &mut rx[..count]).await?;

            words[offset..offset + count].copy_from_slice(&rx[..count]);
            offset += count;
        }

        Ok(())
    }
}

impl embedded_hal_1::spi::ErrorType for Spi2 {
    type Error = Error;
}

impl embedded_hal_1::spi::SpiBus<u8> for Spi2 {
    fn read(&mut self, words: &mut [u8]) -> Result<(), Self::Error> {
        self.transfer_blocking(words, &[])
    }

    fn write(&mut self, words: &[u8]) -> Result<(), Self::Error> {
        self.transfer_blocking(&mut [], words)
    }

    fn transfer(
        &mut self,
        read: &mut [u8],
        write: &[u8],
    ) -> Result<(), Self::Error> {
        self.transfer_blocking(read, write)
    }

    fn transfer_in_place(&mut self, words: &mut [u8]) -> Result<(), Self::Error> {
        self.transfer_in_place_blocking(words)
    }

    fn flush(&mut self) -> Result<(), Self::Error> {
        wait_idle_blocking()
    }
}

impl embedded_hal_async::spi::SpiBus<u8> for Spi2 {
    async fn read(&mut self, words: &mut [u8]) -> Result<(), Self::Error> {
        self.transfer_async(words, &[]).await
    }

    async fn write(&mut self, words: &[u8]) -> Result<(), Self::Error> {
        self.transfer_async(&mut [], words).await
    }

    async fn transfer(
        &mut self,
        read: &mut [u8],
        write: &[u8],
    ) -> Result<(), Self::Error> {
        self.transfer_async(read, write).await
    }

    async fn transfer_in_place(&mut self, words: &mut [u8]) -> Result<(), Self::Error> {
        self.transfer_in_place_async(words).await
    }

    async fn flush(&mut self) -> Result<(), Self::Error> {
        wait_idle_async().await
    }
}
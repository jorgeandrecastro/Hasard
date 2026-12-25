//! SPI2 master driver for ESP32-C3.
//!
//! CPU-controlled, 1-bit, full-duplex SPI.
//! The driver uses the GPIO matrix and software chip-select.
//!
//! * Only one [`Spi2`] instance may exist at a time. Creating a second one
//!   returns [`Error::InUse`]. Dropping the instance releases the pins and
//!   the peripheral clock.
//! * Transfers are split into chunks of at most 64 bytes.
//! * [`Spi2::new_tx_only`] creates a write-only bus (no MISO pin), which is
//!   all that displays such as the GC9A01 need.
//! * [`Spi2::set_config`] changes frequency and mode at run time.
//! * With `spi-irq`, the async implementation is interrupt-driven: it arms
//!   the `SPI_TRANS_DONE` interrupt, returns `Poll::Pending` and the handler
//!   wakes the waiting task without touching the CPU buffer. Without it, the
//!   async implementation falls back to cooperative polling (with a spin
//!   budget), exactly like the non-`spi-irq` I2C and UART drivers. One
//!   consequence: in `spi-irq` mode there is no poll budget, so a transfer
//!   whose completion interrupt never fires waits forever unless the caller
//!   races it against a timeout of its own — the same trade-off as `i2c-irq`.
//!
//! # Frequency
//!
//! Because the GPIO matrix is used, the frequency is limited to
//! [`MAX_FREQUENCY_HZ`]. This is a conservative limit; reading MISO reliably
//! at the upper end of the range may require lower frequencies, so validate
//! full-duplex operation with a loopback test on your hardware.

use core::fmt;
#[cfg(not(feature = "spi-irq"))]
use core::future::poll_fn;
use core::hint::spin_loop;
use core::sync::atomic::{AtomicBool, Ordering};
use core::task::Poll;

use crate::pac;

const MAX_PIN: u8 = 21;
const FIFO_LEN: usize = 64;
const SPIN_BUDGET: usize = 2_000_000;

/// Highest frequency accepted when routing SPI through the GPIO matrix.
pub const MAX_FREQUENCY_HZ: u32 = 40_000_000;

// ESP32-C3 GPIO matrix signal indices.
const SIG_FSPICLK: u8 = 63;
const SIG_FSPIQ: u8 = 64;
const SIG_FSPID: u8 = 65;
/// Matrix output index meaning "plain GPIO output".
const SIG_GPIO_OUT: u8 = 128;

// GP-SPI2 register offsets.
const REG_CMD: usize = 0x0000;
const REG_CLOCK: usize = 0x000C;
const REG_USER: usize = 0x0010;
const REG_MS_DLEN: usize = 0x001C;
const REG_MISC: usize = 0x0020;
// On the ESP32-C3 the SPI2 completion interrupt lives in the DMA interrupt
// registers, even for CPU-controlled transfers (bit 12, `TRANS_DONE`).
#[cfg(feature = "spi-irq")]
const REG_DMA_INT_ENA: usize = 0x0034;
const REG_DMA_INT_CLR: usize = 0x0038;
#[cfg(feature = "spi-irq")]
const REG_DMA_INT_RAW: usize = 0x003C;
const REG_CLK_GATE: usize = 0x00E8;
const REG_W0: usize = 0x0098;

const CMD_USR: u32 = 1 << 24;
const CMD_UPDATE: u32 = 1 << 23;

const USER_DOUTDIN: u32 = 1 << 0;
const USER_CK_OUT_EDGE: u32 = 1 << 9;
const USER_MOSI: u32 = 1 << 27;
const USER_MISO: u32 = 1 << 28;

const INT_TRANS_DONE: u32 = 1 << 12;
const MISC_CK_IDLE_EDGE: u32 = 1 << 29;
const MISC_DISABLE_ALL_CS: u32 = 0x3F;

const CLK_GATE_ENABLE_MASTER: u32 = (1 << 0) | (1 << 1) | (1 << 2);

/// Guards against several `Spi2` instances.
///
/// The ESP32-C3 is a single-core RV32IMC part without atomic read-modify-write
/// instructions, so a plain load/store pair is used. This is sufficient unless
/// an interrupt handler creates a `Spi2` concurrently.
static IN_USE: AtomicBool = AtomicBool::new(false);

fn acquire() -> Result<(), Error> {
    if IN_USE.load(Ordering::Acquire) {
        return Err(Error::InUse);
    }
    IN_USE.store(true, Ordering::Release);
    Ok(())
}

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
    /// Invalid pin, frequency or buffer length.
    InvalidArgument,
    /// The peripheral did not become idle in time.
    Timeout,
    /// `Spi2` is already instantiated.
    InUse,
    /// A read was requested on a bus created with [`Spi2::new_tx_only`].
    RxDisabled,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidArgument => "invalid SPI argument",
            Self::Timeout => "SPI operation timed out",
            Self::InUse => "SPI2 is already in use",
            Self::RxDisabled => "SPI bus is configured TX-only",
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
    unsafe { core::ptr::read_volatile(base().add(offset).cast::<u32>()) }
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
    #[cfg(feature = "spi-irq")]
    {
        irq::IrqWait::new().await
    }
    #[cfg(not(feature = "spi-irq"))]
    {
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

/// GPIO usable for SPI: within range and not wired to the SPI flash.
///
/// GPIO12..=GPIO17 are connected to the flash on almost all ESP32-C3 modules.
fn pin_is_valid(pin: u8) -> bool {
    pin <= MAX_PIN && !(12..=17).contains(&pin)
}

fn divider_for(config: Config) -> Result<crate::spi_clock::Divider, Error> {
    if config.frequency == 0 || config.frequency > MAX_FREQUENCY_HZ {
        return Err(Error::InvalidArgument);
    }

    crate::spi_clock::calculate(crate::spi_clock::SOURCE_HZ, config.frequency)
        .ok_or(Error::InvalidArgument)
}

fn configure_output_pin(pin: u8, signal: u8) {
    let io_mux = unsafe { pac::IO_MUX::steal() };
    let gpio = unsafe { pac::GPIO::steal() };

    io_mux
        .gpio(pin as usize)
        .modify(|_, w| unsafe { w.mcu_sel().bits(1) });

    // Output enable is driven by the GPIO enable register (set below),
    // not by the peripheral.
    gpio.func_out_sel_cfg(pin as usize).write(|w| unsafe {
        w.out_sel().bits(signal);
        w.oen_sel().set_bit()
    });

    gpio.enable_w1ts().write(|w| unsafe { w.bits(1 << pin) });
}

fn configure_input_pin(pin: u8, signal: u8) {
    let io_mux = unsafe { pac::IO_MUX::steal() };
    let gpio = unsafe { pac::GPIO::steal() };

    io_mux.gpio(pin as usize).modify(|_, w| unsafe {
        w.mcu_sel().bits(1);
        w.fun_ie().set_bit()
    });

    gpio.enable_w1tc().write(|w| unsafe { w.bits(1 << pin) });

    gpio.func_in_sel_cfg(signal as usize).write(|w| unsafe {
        w.in_sel().bits(pin);
        w.sel().set_bit()
    });
}

/// Gives an output pin back to plain GPIO use and disables its output.
fn release_output_pin(pin: u8) {
    let gpio = unsafe { pac::GPIO::steal() };

    gpio.func_out_sel_cfg(pin as usize).write(|w| unsafe {
        w.out_sel().bits(SIG_GPIO_OUT);
        w.oen_sel().clear_bit()
    });

    gpio.enable_w1tc().write(|w| unsafe { w.bits(1 << pin) });
}

/// Disconnects the MISO input.
fn release_input_pin(pin: u8, signal: u8) {
    let io_mux = unsafe { pac::IO_MUX::steal() };
    let gpio = unsafe { pac::GPIO::steal() };

    gpio.func_in_sel_cfg(signal as usize).write(|w| unsafe {
        w.in_sel().bits(0);
        w.sel().clear_bit()
    });

    io_mux
        .gpio(pin as usize)
        .modify(|_, w| w.fun_ie().clear_bit());
}

/// ESP32-C3 GP-SPI2 master.
pub struct Spi2 {
    sclk: u8,
    mosi: u8,
    miso: Option<u8>,
    actual_frequency: u32,
    /// Value last latched into `MS_DLEN`, to skip redundant updates.
    last_dlen: Option<u32>,
}

impl Spi2 {
    /// Initializes GP-SPI2 in full-duplex mode.
    ///
    /// `sclk`, `mosi`, and `miso` are GPIO numbers, not pin objects.
    /// GPIO12..=GPIO17 (SPI flash) are rejected.
    ///
    /// Only one instance may exist at a time.
    pub fn new(sclk: u8, mosi: u8, miso: u8, config: Config) -> Result<Self, Error> {
        Self::create(sclk, mosi, Some(miso), config)
    }

    /// Initializes GP-SPI2 as a write-only bus (no MISO pin).
    ///
    /// Reads, `transfer` and `transfer_in_place` return [`Error::RxDisabled`].
    pub fn new_tx_only(sclk: u8, mosi: u8, config: Config) -> Result<Self, Error> {
        Self::create(sclk, mosi, None, config)
    }

    fn create(sclk: u8, mosi: u8, miso: Option<u8>, config: Config) -> Result<Self, Error> {
        if !pin_is_valid(sclk) || !pin_is_valid(mosi) || sclk == mosi {
            return Err(Error::InvalidArgument);
        }

        if let Some(miso) = miso
            && (!pin_is_valid(miso) || miso == sclk || miso == mosi)
        {
            return Err(Error::InvalidArgument);
        }

        let divider = divider_for(config)?;

        acquire()?;

        // From here on, dropping `spi` releases everything.
        let mut spi = Self {
            sclk,
            mosi,
            miso,
            actual_frequency: divider.actual_hz,
            last_dlen: None,
        };

        Self::enable_peripheral();

        configure_output_pin(sclk, SIG_FSPICLK);
        configure_output_pin(mosi, SIG_FSPID);
        if let Some(miso) = miso {
            configure_input_pin(miso, SIG_FSPIQ);
        }

        spi.apply(config, divider)?;

        #[cfg(feature = "spi-irq")]
        irq::bind();

        Ok(spi)
    }

    fn enable_peripheral() {
        let system = unsafe { pac::SYSTEM::steal() };

        system
            .perip_clk_en0()
            .modify(|_, w| w.spi2_clk_en().set_bit());

        system
            .perip_rst_en0()
            .modify(|_, w| w.spi2_rst().set_bit());

        system
            .perip_rst_en0()
            .modify(|_, w| w.spi2_rst().clear_bit());

        let clk_gate = read_reg(REG_CLK_GATE);
        write_reg(REG_CLK_GATE, clk_gate | CLK_GATE_ENABLE_MASTER);
    }

    /// Writes mode and clock registers and latches them.
    fn apply(&mut self, config: Config, divider: crate::spi_clock::Divider) -> Result<(), Error> {
        let (cpol, cpha) = config.mode.polarity_phase();

        // Disable all hardware CS outputs: this implementation uses
        // a software-controlled CS pin at the device layer.
        let mut misc = MISC_DISABLE_ALL_CS;
        if cpol {
            misc |= MISC_CK_IDLE_EDGE;
        }

        let mut user = USER_DOUTDIN | USER_MOSI | USER_MISO;
        if cpha {
            user |= USER_CK_OUT_EDGE;
        }

        write_reg(REG_MISC, misc);
        write_reg(REG_USER, user);
        write_reg(REG_CLOCK, divider.register);

        sync_registers()?;

        self.actual_frequency = divider.actual_hz;
        self.last_dlen = None;

        Ok(())
    }

    /// Changes frequency and mode at run time.
    ///
    /// Waits for any running transfer to finish first. Chip-select handling is
    /// not affected. On error the previous configuration may be partially
    /// applied; call `set_config` again with a valid configuration.
    pub fn set_config(&mut self, config: Config) -> Result<(), Error> {
        let divider = divider_for(config)?;
        wait_idle_blocking()?;
        self.apply(config, divider)
    }

    /// Returns the actual SPI clock frequency.
    pub const fn actual_frequency(&self) -> u32 {
        self.actual_frequency
    }

    /// Returns `true` if the bus has no MISO pin.
    pub const fn is_tx_only(&self) -> bool {
        self.miso.is_none()
    }

    /// Loads `tx` into the CPU buffer, latches the length if it changed and
    /// starts the transfer.
    ///
    /// `tx` must not be empty and must contain at most `FIFO_LEN` bytes.
    /// The previous operation must have completed before calling this.
    fn load_and_start(&mut self, tx: &[u8]) -> Result<(), Error> {
        for word_index in 0..tx.len().div_ceil(4) {
            let start = word_index * 4;
            let end = (start + 4).min(tx.len());

            let mut bytes = [0u8; 4];
            bytes[..end - start].copy_from_slice(&tx[start..end]);

            write_reg(REG_W0 + word_index * 4, u32::from_le_bytes(bytes));
        }

        let dlen = (tx.len() as u32 * 8) - 1;

        // MS_DLEN lives in the APB domain: it must be latched with
        // SPI_UPDATE before USR, otherwise the hardware keeps the old length.
        // Skip the latch when the length is unchanged (typical for streaming).
        if self.last_dlen != Some(dlen) {
            write_reg(REG_MS_DLEN, dlen);
            sync_registers()?;
            self.last_dlen = Some(dlen);
        }

        // Drop any stale completion from a previous transfer (e.g. one whose
        // wait was cancelled): the flag must belong to the transfer that is
        // about to start, not to an older one.
        write_reg(REG_DMA_INT_CLR, INT_TRANS_DONE);
        #[cfg(feature = "spi-irq")]
        irq::reset();

        write_reg(REG_CMD, CMD_USR);

        Ok(())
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
        self.load_and_start(tx)
    }

    fn read_transfer(&self, rx: &mut [u8]) {
        if self.miso.is_none() {
            return;
        }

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
        self.load_and_start(tx)?;
        wait_idle_async().await?;
        self.read_transfer(rx);

        Ok(())
    }

    fn transfer_blocking(&mut self, read: &mut [u8], write: &[u8]) -> Result<(), Error> {
        if !read.is_empty() && self.miso.is_none() {
            return Err(Error::RxDisabled);
        }

        let total = read.len().max(write.len());
        let mut offset = 0;

        let mut tx = [0xFF; FIFO_LEN];
        let mut rx = [0u8; FIFO_LEN];

        while offset < total {
            let count = (total - offset).min(FIFO_LEN);
            tx.fill(0xFF);

            let write_count = write.len().saturating_sub(offset).min(count);
            if write_count > 0 {
                tx[..write_count].copy_from_slice(&write[offset..offset + write_count]);
            }

            self.exchange_blocking(&tx[..count], &mut rx[..count])?;

            let read_count = read.len().saturating_sub(offset).min(count);
            if read_count > 0 {
                read[offset..offset + read_count].copy_from_slice(&rx[..read_count]);
            }

            offset += count;
        }

        Ok(())
    }

    async fn transfer_async(&mut self, read: &mut [u8], write: &[u8]) -> Result<(), Error> {
        if !read.is_empty() && self.miso.is_none() {
            return Err(Error::RxDisabled);
        }

        let total = read.len().max(write.len());
        let mut offset = 0;

        let mut tx = [0xFF; FIFO_LEN];
        let mut rx = [0u8; FIFO_LEN];

        while offset < total {
            let count = (total - offset).min(FIFO_LEN);
            tx.fill(0xFF);

            let write_count = write.len().saturating_sub(offset).min(count);
            if write_count > 0 {
                tx[..write_count].copy_from_slice(&write[offset..offset + write_count]);
            }

            self.exchange_async(&tx[..count], &mut rx[..count]).await?;

            let read_count = read.len().saturating_sub(offset).min(count);
            if read_count > 0 {
                read[offset..offset + read_count].copy_from_slice(&rx[..read_count]);
            }

            offset += count;
        }

        Ok(())
    }

    fn transfer_in_place_blocking(&mut self, words: &mut [u8]) -> Result<(), Error> {
        if !words.is_empty() && self.miso.is_none() {
            return Err(Error::RxDisabled);
        }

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
        if !words.is_empty() && self.miso.is_none() {
            return Err(Error::RxDisabled);
        }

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

impl Drop for Spi2 {
    fn drop(&mut self) {
        // Let a running transfer finish; ignore a timeout, we are shutting down.
        let _ = wait_idle_blocking();

        #[cfg(feature = "spi-irq")]
        irq::disarm();

        release_output_pin(self.sclk);
        release_output_pin(self.mosi);
        if let Some(miso) = self.miso {
            release_input_pin(miso, SIG_FSPIQ);
        }

        let system = unsafe { pac::SYSTEM::steal() };
        system
            .perip_clk_en0()
            .modify(|_, w| w.spi2_clk_en().clear_bit());

        IN_USE.store(false, Ordering::Release);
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

    fn transfer(&mut self, read: &mut [u8], write: &[u8]) -> Result<(), Self::Error> {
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

    async fn transfer(&mut self, read: &mut [u8], write: &[u8]) -> Result<(), Self::Error> {
        self.transfer_async(read, write).await
    }

    async fn transfer_in_place(&mut self, words: &mut [u8]) -> Result<(), Self::Error> {
        self.transfer_in_place_async(words).await
    }

    async fn flush(&mut self) -> Result<(), Self::Error> {
        wait_idle_async().await
    }
}

/// Interrupt-driven completion (feature `spi-irq`).
///
/// The handler clears and masks `TRANS_DONE`, records the event and wakes the
/// waiting task. It never touches the CPU buffer; the task re-checks the
/// `USR` busy bit before reading the received data, so a transfer that
/// finished before the interrupt was armed is not lost.
#[cfg(feature = "spi-irq")]
mod irq {
    use super::*;
    use crate::interrupt::{self, Interrupt, Priority};
    use core::cell::RefCell;
    use core::future::Future;
    use core::pin::Pin;
    use core::task::{Context, Waker};
    use critical_section::Mutex;

    /// State shared between the interrupt handler and the wait future.
    struct IrqState {
        /// Set by the handler when `TRANS_DONE` fires.
        done: bool,
        waker: Option<Waker>,
    }

    static STATE: Mutex<RefCell<IrqState>> = Mutex::new(RefCell::new(IrqState {
        done: false,
        waker: None,
    }));

    /// Binds the `SPI2` handler. `TRANS_DONE` stays masked until a wait arms it.
    pub(super) fn bind() {
        interrupt::bind(Interrupt::SPI2, spi2_interrupt_handler, Priority::P1);
    }

    /// Clears any stale completion before a new transfer starts.
    pub(super) fn reset() {
        critical_section::with(|cs| {
            STATE.borrow_ref_mut(cs).done = false;
        });
        write_reg(REG_DMA_INT_CLR, INT_TRANS_DONE);
    }

    /// Masks `TRANS_DONE`, clears its raw flag and forgets the waker/event.
    /// Called on cancellation, on completion and when `Spi2` is dropped, so
    /// no late event can fire into a later transfer.
    pub(super) fn disarm() {
        critical_section::with(|cs| {
            let ena = read_reg(REG_DMA_INT_ENA);
            write_reg(REG_DMA_INT_ENA, ena & !INT_TRANS_DONE);
            write_reg(REG_DMA_INT_CLR, INT_TRANS_DONE);
            let mut state = STATE.borrow_ref_mut(cs);
            state.done = false;
            state.waker = None;
        });
    }

    /// `SPI2` interrupt handler.
    extern "C" fn spi2_interrupt_handler() {
        critical_section::with(|cs| {
            let raw = read_reg(REG_DMA_INT_RAW);
            if raw & INT_TRANS_DONE == 0 {
                return;
            }
            // Acknowledge and mask: the task re-arms if it waits again.
            write_reg(REG_DMA_INT_CLR, INT_TRANS_DONE);
            let ena = read_reg(REG_DMA_INT_ENA);
            write_reg(REG_DMA_INT_ENA, ena & !INT_TRANS_DONE);
            let mut state = STATE.borrow_ref_mut(cs);
            state.done = true;
            if let Some(waker) = state.waker.take() {
                waker.wake();
            }
        });
    }

    /// Future that completes when no transfer is running any more.
    pub(super) struct IrqWait;

    impl IrqWait {
        pub(super) fn new() -> Self {
            Self
        }
    }

    impl Future for IrqWait {
        type Output = Result<(), Error>;

        fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
            // Fast path, and the re-check that closes the arming race: a
            // short transfer may already be over before we get here.
            if !is_busy() {
                disarm();
                return Poll::Ready(Ok(()));
            }

            let done = critical_section::with(|cs| {
                let mut state = STATE.borrow_ref_mut(cs);
                if state.done {
                    state.done = false;
                    true
                } else {
                    // Register and arm inside the critical section: the
                    // handler cannot fire between the check and the arm.
                    match &state.waker {
                        Some(w) if w.will_wake(cx.waker()) => {}
                        _ => state.waker = Some(cx.waker().clone()),
                    }
                    let ena = read_reg(REG_DMA_INT_ENA);
                    write_reg(REG_DMA_INT_ENA, ena | INT_TRANS_DONE);
                    false
                }
            });

            if done || !is_busy() {
                disarm();
                return Poll::Ready(Ok(()));
            }

            Poll::Pending
        }
    }

    impl Drop for IrqWait {
        /// Cancellation: mask the interrupt so a late event cannot fire.
        fn drop(&mut self) {
            disarm();
        }
    }
}
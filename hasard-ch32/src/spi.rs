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
    }
}
use sealed::Instance;

/// SPI1 (PA5=SCK, PA6=MISO, PA7=MOSI).
pub struct Spi1;
impl Instance for Spi1 {
    fn regs() -> Regs { pac::SPI1 }
    fn enable_clock() { crate::rcc::enable_spi1(); }
}

/// SPI2 (PB13=SCK, PB14=MISO, PB15=MOSI).
pub struct Spi2;
impl Instance for Spi2 {
    fn regs() -> Regs { pac::SPI2 }
    fn enable_clock() { crate::rcc::enable_spi2(); }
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
        // clear any lingering OVR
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
        this
    }
}

impl<T: Instance, SCK, MISO, MOSI> embedded_hal::spi::ErrorType for Spi<T, SCK, MISO, MOSI> {
    type Error = Error;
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

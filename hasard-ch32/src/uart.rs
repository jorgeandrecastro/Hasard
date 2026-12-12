//! USART1 blocking and cooperative-polling support for CH32V203.

use core::fmt;
use core::future::poll_fn;
use core::task::Poll;

use crate::gpio::{Mode, PA9, PA10, Speed};
use crate::pac::usart::Usart;
use crate::pac::USART1;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Config {
    pub baud: u32,
    pub pclk2_hz: u32,
}

impl Config {
    pub const fn new() -> Self {
        Self {
            baud: 115_200,
            pclk2_hz: 8_000_000,
        }
    }

    pub const fn baud(mut self, baud: u32) -> Self {
        self.baud = baud;
        self
    }

    pub const fn pclk2_hz(mut self, hz: u32) -> Self {
        self.pclk2_hz = hz;
        self
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidConfig,
}

pub struct Uart1<TX = PA9, RX = PA10> {
    _tx: TX,
    _rx: RX,
    regs: Usart,
}

pub struct Uart1Tx {
    regs: Usart,
}

pub struct Uart1Rx {
    regs: Usart,
}

impl<TX: TxPin, RX: RxPin> Uart1<TX, RX> {
    pub fn new(mut tx: TX, mut rx: RX, config: Config) -> Result<Self, Error> {
        if config.baud == 0 || config.pclk2_hz == 0 {
            return Err(Error::InvalidConfig);
        }

        crate::rcc::enable_usart1();
        TX::configure(&mut tx);
        RX::configure(&mut rx);

        let rcc = crate::pac::RCC;
        rcc.apb2pcenr().modify(|v| v.set_afioen(true));
        crate::pac::AFIO.pcfr1().modify(|v| v.set_usart1_rm(false));

        let regs = USART1;
        regs.ctlr1().modify(|v| v.set_ue(false));

        let divisor = 16u64 * config.baud as u64;
        let mantissa = ((config.pclk2_hz as u64 / divisor).min(0xfff)) as u16;
        let remainder = config.pclk2_hz as u64 % divisor;
        let fraction = ((remainder * 16 + divisor / 2) / divisor).min(15) as u8;
        regs.brr().write(|v| {
            v.set_div_mantissa(mantissa);
            v.set_div_fraction(fraction);
        });

        regs.ctlr1().modify(|v| {
            v.set_m(false);
            v.set_pce(false);
            v.set_re(true);
            v.set_te(true);
            v.set_ue(true);
        });

        Ok(Self {
            _tx: tx,
            _rx: rx,
            regs,
        })
    }

    pub fn split(self) -> (Uart1Tx, Uart1Rx) {
        (
            Uart1Tx { regs: self.regs },
            Uart1Rx { regs: self.regs },
        )
    }
}

impl Uart1Tx {
    pub fn write_all(&mut self, bytes: &[u8]) -> Result<(), Error> {
        for &byte in bytes {
            while !self.regs.statr().read().txe() {
                core::hint::spin_loop();
            }
            self.regs.datar().write(|v| v.set_dr(byte as u16));
        }
        while !self.regs.statr().read().tc() {
            core::hint::spin_loop();
        }
        Ok(())
    }

    pub fn flush(&mut self) -> Result<(), Error> {
        while !self.regs.statr().read().tc() {
            core::hint::spin_loop();
        }
        Ok(())
    }
}

impl fmt::Write for Uart1Tx {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.write_all(s.as_bytes()).map_err(|_| fmt::Error)
    }
}

impl Uart1Rx {
    pub fn read_blocking(&mut self, buf: &mut [u8]) -> Result<usize, Error> {
        if buf.is_empty() {
            return Ok(0);
        }
        while !self.regs.statr().read().rxne() {
            core::hint::spin_loop();
        }
        buf[0] = self.regs.datar().read().dr() as u8;
        Ok(1)
    }

    pub async fn read_async(&mut self, buf: &mut [u8]) -> Result<usize, Error> {
        if buf.is_empty() {
            return Ok(0);
        }
        poll_fn(|_| {
            if self.regs.statr().read().rxne() {
                buf[0] = self.regs.datar().read().dr() as u8;
                Poll::Ready(Ok(1))
            } else {
                Poll::Pending
            }
        })
        .await
    }
}

pub trait TxPin: Sized {
    fn configure(tx: &mut Self);
}

pub trait RxPin: Sized {
    fn configure(rx: &mut Self);
}

impl TxPin for PA9 {
    fn configure(tx: &mut Self) {
        tx.configure(Mode::AlternatePushPull(Speed::Mhz50));
    }
}

impl RxPin for PA10 {
    fn configure(rx: &mut Self) {
        rx.configure(Mode::Input(crate::gpio::Pull::None));
    }
}

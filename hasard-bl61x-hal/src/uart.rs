//! UART driver for the BL616 (controller `UART0`).
//!
//! Blocking transmit/receive through the hardware FIFO, configured from the
//! XCLK: 8N1 by default, baud divisor `XCLK / baud` rounded like the
//! Bouffalo SDK (`(xclk * 10 / baud + 5) / 10`). On the BL616DK, `UART0`
//! uses GPIO21 (TX) and GPIO22 (RX); both pads are routed to the UART
//! function by [`Uart0::new`].
//!
//! Only the polling path is implemented for now (the `i2c` driver is the
//! reference for interrupt-driven transfers).

use core::fmt;

#[cfg(feature = "_clic")]
use core::cell::RefCell;
#[cfg(feature = "_clic")]
use core::sync::atomic::{AtomicBool, Ordering};
#[cfg(feature = "_clic")]
use core::task::Waker;

use core::future::poll_fn;
use core::task::Poll;

use crate::pac;
use crate::time::Hertz;

/// Pad function select value that routes a GPIO to a peripheral (UART
/// uses alternate function 7, I2C uses 5).
const FUNC_UART: u8 = 7;

/// `UART_SIG` values programmed into `glb.uart_cfg1/2` (SDK
/// `GPIO_UART_FUNC_*`).
const UART_SIG_UART0_TX: u8 = 2;
const UART_SIG_UART0_RX: u8 = 3;

/// BL616DK default pins for `UART0`.
pub const UART0_TX_PIN: u8 = 21;
pub const UART0_RX_PIN: u8 = 22;

/// `interrupt_mask` bit for the TX FIFO ready source (SDK layout).
const TX_FIFO_READY: u32 = 1 << 2;
/// `interrupt_mask` bit for the RX FIFO ready source (SDK layout).
const RX_FIFO_READY: u32 = 1 << 3;

/// Default timeout, in status polls (see [`Config::timeout_polls`]).
const DEFAULT_TIMEOUT_POLLS: u32 = 2_000_000;

#[cfg(feature = "_clic")]
static IRQ_WAKER: critical_section::Mutex<RefCell<Option<Waker>>> =
    critical_section::Mutex::new(RefCell::new(None));
#[cfg(feature = "_clic")]
static IRQ_EVENT: AtomicBool = AtomicBool::new(false);

#[cfg(feature = "_clic")]
fn take_irq_waker() -> Option<Waker> {
    critical_section::with(|cs| IRQ_WAKER.borrow(cs).borrow_mut().take())
}

/// UART0 CLIC handler entry point, called from `crate::interrupt`:
/// mask every source so the level line drops, latch the event and wake the
/// parked task (which re-reads the FIFO status).
#[cfg(feature = "_clic")]
pub(crate) extern "C" fn handle_irq() {
    let uart = unsafe { pac::Uart0::steal() };
    uart.interrupt_mask()
        .write(|w| unsafe { w.bits(u32::MAX) });
    uart.interrupt_clear()
        .write(|w| unsafe { w.bits(u32::MAX) });
    IRQ_EVENT.store(true, Ordering::SeqCst);
    if let Some(waker) = take_irq_waker() {
        waker.wake();
    }
}

/// UART configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Config {
    /// Baud rate. Default: 115200.
    pub baudrate: u32,
    /// Actual, already-running XCLK frequency. No default.
    pub xclk: Hertz,
    /// TX pad. Default: GPIO21 (BL616DK).
    pub tx_pin: u8,
    /// RX pad. Default: GPIO22 (BL616DK).
    pub rx_pin: u8,
    /// Status-poll budget per async wait (minimum 1).
    pub timeout_polls: u32,
}

impl Config {
    /// Default configuration for a given XCLK frequency (usable in `const`).
    pub const fn new(xclk: Hertz) -> Self {
        Self {
            baudrate: 115_200,
            xclk,
            tx_pin: UART0_TX_PIN,
            rx_pin: UART0_RX_PIN,
            timeout_polls: DEFAULT_TIMEOUT_POLLS,
        }
    }

    /// Sets the baud rate.
    #[must_use]
    pub const fn baudrate(mut self, baudrate: u32) -> Self {
        self.baudrate = baudrate;
        self
    }

    /// Sets the TX/RX pads.
    #[must_use]
    pub const fn pins(mut self, tx_pin: u8, rx_pin: u8) -> Self {
        self.tx_pin = tx_pin;
        self.rx_pin = rx_pin;
        self
    }
}

/// UART errors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// Baud rate cannot be represented by the 16-bit divisor.
    InvalidArgument,
    /// The peripheral did not progress within the polling budget.
    Timeout,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidArgument => f.write_str("invalid argument"),
            Self::Timeout => f.write_str("timeout"),
        }
    }
}

/// Computes the UART baud divisor (SDK formula, rounded).
fn divisor(xclk: u32, baudrate: u32) -> Result<u16, Error> {
    if baudrate == 0 || xclk == 0 {
        return Err(Error::InvalidArgument);
    }
    let div = (u64::from(xclk) * 10 / u64::from(baudrate) + 5) / 10;
    if div == 0 || div > 0xFFFF {
        return Err(Error::InvalidArgument);
    }
    Ok(div as u16)
}

/// UART0 together with the GLB registers used for its clock and pins.
pub struct Uart0 {
    uart: pac::Uart0,
    glb: pac::Glb,
    #[allow(dead_code)] // kept for future reconfiguration (baud changes)
    config: Config,
}

impl Uart0 {
    /// Configures UART0 (clock, pads, 8N1, FIFOs) on the given pins.
    pub fn new(uart: pac::Uart0, glb: pac::Glb, config: Config) -> Result<Self, Error> {
        let div = divisor(config.xclk.0, config.baudrate)?;
        let this = Self { uart, glb, config };
        this.configure_pins();
        this.configure(div);
        #[cfg(feature = "_clic")]
        crate::interrupt::bind(
            crate::interrupt::ExternalInterrupt::UART0,
            handle_irq,
            crate::interrupt::Priority::DEFAULT,
        );
        Ok(this)
    }

    /// Routes the TX/RX pads to the UART function (SDK
    /// `bflb_gpio_uart_init`: pad alternate function 7 plus the
    /// `GLB_UART_CFG1/2` signal mux).
    fn configure_pins(&self) {
        let glb = &self.glb;
        configure_pad(glb, self.config.tx_pin);
        configure_pad(glb, self.config.rx_pin);

        // Signal mux: pad index modulo 12 selects a 4-bit field, 0..7 in
        // `uart_cfg1`, 8..11 in `uart_cfg2` (SDK `bflb_gpio_uart_init`).
        let mut cfg1 = glb.uart_cfg1().read().bits();
        let mut cfg2 = glb.uart_cfg2().read().bits();
        route_signal(&mut cfg1, &mut cfg2, self.config.tx_pin as usize, UART_SIG_UART0_TX);
        route_signal(&mut cfg1, &mut cfg2, self.config.rx_pin as usize, UART_SIG_UART0_RX);
        glb.uart_cfg1().write(|w| unsafe { w.bits(cfg1) });
        glb.uart_cfg2().write(|w| unsafe { w.bits(cfg2) });
    }

    /// Programs the controller: clock gate, bit period, 8N1, FIFOs.
    fn configure(&self, div: u16) {
        let uart = &self.uart;
        self.glb
            .cgen_cfg1()
            .modify(|_, w| w.cgen_s1a_uart0().set_bit());

        uart.transmit_config()
            .modify(|_, w| w.function().disable());
        uart.receive_config().modify(|_, w| w.function().disable());

        let period = u32::from(div - 1);
        uart.bit_period()
            .write(|w| unsafe { w.transmit().bits(period as u16).receive().bits(period as u16) });

        uart.transmit_config().write(|w| unsafe {
            w.function().enable();
            w.freerun().enable();
            w.word_length().eight();
            w.stop_bits().one();
            w.parity_enable().disable();
            w.transfer_length().bits(0)
        });
        uart.receive_config().write(|w| unsafe {
            w.function().enable();
            w.word_length().eight();
            w.parity_enable().disable();
            w.deglitch_enable().disable();
            w.transfer_length().bits(0)
        });

        uart.fifo_config_1().write(|w| unsafe {
            w.transmit_threshold().bits(7);
            w.receive_threshold().bits(7)
        });

        uart.fifo_config_0()
            .write(|w| w.transmit_clear().clear().receive_clear().clear());

        uart.interrupt_mask()
            .write(|w| unsafe { w.bits(0xFFFF_FFFF) });
    }

    /// Writes bytes, waiting for FIFO space as needed.
    pub fn write(&mut self, data: &[u8]) {
        for &byte in data {
            while self.uart.fifo_config_1().read().transmit_count().bits() == 0 {
                core::hint::spin_loop();
            }
            self.uart
                .data_write()
                .write(|w| unsafe { w.value().bits(byte) });
        }
    }

    /// Waits until every queued byte has left the transmitter.
    pub fn flush(&mut self) {
        while self.uart.fifo_config_1().read().transmit_count().bits() != 0 {
            core::hint::spin_loop();
        }
        while self.uart.interrupt_state().read().bits() & 1 != 0 {
            core::hint::spin_loop();
        }
    }

    /// Reads whatever is available into `buf` (at most one byte is waited
    /// for), returning the number of bytes read.
    pub fn read(&mut self, buf: &mut [u8]) -> usize {
        let mut n = 0;
        for slot in buf.iter_mut() {
            if n != 0 && self.uart.fifo_config_1().read().receive_count().bits() == 0 {
                break;
            }
            while self.uart.fifo_config_1().read().receive_count().bits() == 0 {
                core::hint::spin_loop();
            }
            *slot = self.uart.data_read().read().value().bits();
            n += 1;
        }
        n
    }

    /// Masks or unmasks one interrupt source bit (`interrupt_mask`).
    #[cfg(feature = "_clic")]
    fn set_source_masked(&self, bit: u32, masked: bool) {
        let mut mask = self.uart.interrupt_mask().read().bits();
        if masked {
            mask |= bit;
        } else {
            mask &= !bit;
        }
        self.uart
            .interrupt_mask()
            .write(|w| unsafe { w.bits(mask) });
    }

    /// Waits until `ready()` holds or the poll budget expires.
    ///
    /// Without `i2c-irq`-style CLIC support (`_clic`) this is cooperative
    /// polling (the waker is woken on every pending poll). With it, the
    /// wait parks and the UART0 line 44 handler wakes it after masking the
    /// sources.
    async fn wait(&self, source: u32, ready: impl Fn() -> bool) -> Result<(), Error> {
        #[cfg(not(feature = "_clic"))]
        let _ = source;
        let mut remaining = self.config.timeout_polls;
        poll_fn(|cx| {
            if ready() {
                #[cfg(feature = "_clic")]
                let _ = take_irq_waker();
                return Poll::Ready(Ok(()));
            }
            if remaining == 0 {
                return Poll::Ready(Err(Error::Timeout));
            }
            remaining -= 1;
            #[cfg(feature = "_clic")]
            {
                critical_section::with(|cs| {
                    *IRQ_WAKER.borrow(cs).borrow_mut() = Some(cx.waker().clone());
                });
                self.set_source_masked(source, false);
                if IRQ_EVENT.swap(false, Ordering::SeqCst) {
                    cx.waker().wake_by_ref();
                } else if ready() {
                    let _ = take_irq_waker();
                    return Poll::Ready(Ok(()));
                }
            }
            #[cfg(not(feature = "_clic"))]
            cx.waker().wake_by_ref();
            Poll::Pending
        })
        .await
    }

    /// Waits for FIFO space and writes all bytes.
    pub async fn write_async(&mut self, data: &[u8]) -> Result<(), Error> {
        for &byte in data {
            self.wait(TX_FIFO_READY, || {
                self.uart.fifo_config_1().read().transmit_count().bits() != 0
            })
            .await?;
            self.uart
                .data_write()
                .write(|w| unsafe { w.value().bits(byte) });
        }
        Ok(())
    }

    /// Waits for at least one received byte, then drains the FIFO into
    /// `buf`, returning the number of bytes copied.
    pub async fn read_async(&mut self, buf: &mut [u8]) -> Result<usize, Error> {
        self.wait(RX_FIFO_READY, || {
            self.uart.fifo_config_1().read().receive_count().bits() != 0
        })
        .await?;
        let mut n = 0;
        for slot in buf.iter_mut() {
            if self.uart.fifo_config_1().read().receive_count().bits() == 0 {
                break;
            }
            *slot = self.uart.data_read().read().value().bits();
            n += 1;
        }
        Ok(n)
    }
}

/// Configures a BL616DK UART pad (alternate function 7, pull-up, schmitt
/// trigger, drive 1, interrupt masked). Pads other than GPIO21/22 are
/// ignored: add their `gpio_cfg` arm when using another board wiring.
fn configure_pad(glb: &pac::Glb, pin: u8) {
    match pin {
        21 => {
            glb.gpio_cfg21().write(|w| unsafe {
            w.reg_gpio_21_ie().set_bit();
            w.reg_gpio_21_smt().set_bit();
            w.reg_gpio_21_drv().bits(1);
            w.reg_gpio_21_pu().set_bit();
            w.reg_gpio_21_func_sel().bits(FUNC_UART);
            w.reg_gpio_21_int_mask().set_bit();
                w.reg_gpio_21_mode().bits(1)
            });
        }
        22 => {
            glb.gpio_cfg22().write(|w| unsafe {
            w.reg_gpio_22_ie().set_bit();
            w.reg_gpio_22_smt().set_bit();
            w.reg_gpio_22_drv().bits(1);
            w.reg_gpio_22_pu().set_bit();
            w.reg_gpio_22_func_sel().bits(FUNC_UART);
            w.reg_gpio_22_int_mask().set_bit();
                w.reg_gpio_22_mode().bits(1)
            });
        }
        _ => {}
    }
}

/// Assigns `func` to the 4-bit signal field of pad `pin` in the
/// `uart_cfg1`/`uart_cfg2` pair and clears any other field with the same
/// value (SDK duplicate handling). Pads 0..7 live in `cfg1`, 8..11 in
/// `cfg2`; higher pads do not reach the UART mux.
fn route_signal(cfg1: &mut u32, cfg2: &mut u32, pin: usize, func: u8) {
    let sig = pin % 12;
    let field = |reg: &u32, index: usize| (reg >> (index * 4)) & 0xF;
    let set = |reg: &mut u32, index: usize, value: u32| {
        *reg = (*reg & !(0xF << (index * 4))) | (value << (index * 4));
    };
    if sig < 8 {
        set(cfg1, sig, u32::from(func));
        for i in 0..8 {
            if i != sig && field(cfg1, i) == u32::from(func) {
                set(cfg1, i, 0xF);
            }
        }
        for i in 0..4 {
            if field(cfg2, i) == u32::from(func) {
                set(cfg2, i, 0xF);
            }
        }
    } else {
        set(cfg2, sig - 8, u32::from(func));
        for i in 8..12 {
            if i != sig && field(cfg2, i - 8) == u32::from(func) {
                set(cfg2, i - 8, 0xF);
            }
        }
        for i in 0..8 {
            if field(cfg1, i) == u32::from(func) {
                set(cfg1, i, 0xF);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divisor_matches_sdk_formula() {
        // 40 MHz / 115200 => 347.22 -> rounded 347
        assert_eq!(divisor(40_000_000, 115_200), Ok(347));
        // 40 MHz / 2 MHz => 20 exactly
        assert_eq!(divisor(40_000_000, 2_000_000), Ok(20));
        assert_eq!(divisor(40_000_000, 0), Err(Error::InvalidArgument));
        assert_eq!(divisor(0, 115_200), Err(Error::InvalidArgument));
        // Too slow for a 16-bit divisor.
        assert_eq!(divisor(40_000_000, 100), Err(Error::InvalidArgument));
    }

    #[test]
    fn route_signal_sets_field_and_clears_duplicates() {
        let mut cfg1 = 0u32;
        let mut cfg2 = 0u32;
        route_signal(&mut cfg1, &mut cfg2, 21, UART_SIG_UART0_TX); // sig 9 -> cfg2 field 1
        assert_eq!((cfg2 >> 4) & 0xF, u32::from(UART_SIG_UART0_TX));
        route_signal(&mut cfg1, &mut cfg2, 22, UART_SIG_UART0_RX); // sig 10 -> cfg2 field 2
        assert_eq!((cfg2 >> 8) & 0xF, u32::from(UART_SIG_UART0_RX));
        // Re-routing TX to another pad must clear the previous TX field.
        route_signal(&mut cfg1, &mut cfg2, 16, UART_SIG_UART0_TX); // sig 4 -> cfg1 field 4
        assert_eq!((cfg1 >> 16) & 0xF, u32::from(UART_SIG_UART0_TX));
        assert_eq!((cfg2 >> 4) & 0xF, 0xF);
    }
}

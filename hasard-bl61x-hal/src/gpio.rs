//! GPIO driver for the BL616 (software-controlled pins).
//!
//! Provides push-pull outputs and pull-configured inputs. The pad
//! configuration registers are accessed by address because the PAC exposes
//! one distinct type per pin while the hardware layout is a contiguous
//! array (`gpio_cfg0` at GLB + 0x8c4, one 32-bit register per pad, SDK
//! layout).

use core::convert::Infallible;

use embedded_hal::digital::{ErrorType, InputPin, OutputPin};

/// GLB base plus the `gpio_cfg0` offset.
const GPIO_CFG_BASE: usize = 0x2000_08C4;
/// Highest pad index with a `gpio_cfg` register on BL616.
const MAX_PIN: u8 = 45;

// Bit positions inside a `gpio_cfgN` register (PAC field offsets).
const IE: u32 = 1 << 0;
const SMT: u32 = 1 << 1;
const DRV_SHIFT: u32 = 2;
const OE: u32 = 1 << 6;
const FUNC_SHIFT: u32 = 8;
const PU: u32 = 1 << 4;
const PD: u32 = 1 << 5;
const INT_MODE_SHIFT: u32 = 16;
const INT_MODE_MASK: u32 = 0xF << INT_MODE_SHIFT;
const INT_CLR: u32 = 1 << 20;
const INT_STAT: u32 = 1 << 21;
const INT_MASK_BIT: u32 = 1 << 22;
const O: u32 = 1 << 24;
const I: u32 = 1 << 28;
const MODE_SHIFT: u32 = 30;
/// `func_sel` value that makes a pad a software-controlled GPIO.
const FUNC_GPIO: u32 = 11;

/// Input pull resistor configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Pull {
    /// No pull resistor.
    None,
    /// Pull-up resistor.
    Up,
    /// Pull-down resistor.
    Down,
}

/// GPIO interrupt trigger mode (matches BL616 GLB GPIO interrupt mode values).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum InterruptMode {
    /// Synchronous falling edge.
    SyncFallingEdge = 0,
    /// Synchronous rising edge.
    SyncRisingEdge = 1,
    /// Synchronous low level.
    SyncLowLevel = 2,
    /// Synchronous high level.
    SyncHighLevel = 3,
    /// Synchronous both edges.
    SyncBothEdges = 4,
    /// Asynchronous falling edge.
    AsyncFallingEdge = 8,
    /// Asynchronous rising edge.
    AsyncRisingEdge = 9,
    /// Asynchronous low level.
    AsyncLowLevel = 10,
    /// Asynchronous high level.
    AsyncHighLevel = 11,
}

fn read_cfg(pin: u8) -> u32 {
    // SAFETY: `gpio_cfgN` is a 32-bit MMIO register at a fixed offset.
    unsafe { core::ptr::read_volatile((GPIO_CFG_BASE + pin as usize * 4) as *const u32) }
}

fn write_cfg(pin: u8, value: u32) {
    // SAFETY: same register, volatile write.
    unsafe { core::ptr::write_volatile((GPIO_CFG_BASE + pin as usize * 4) as *mut u32, value) }
}

/// Push-pull software GPIO output.
#[derive(Clone, Copy, Debug)]
pub struct Output {
    pin: u8,
}

impl Output {
    /// Configures `pin` as a push-pull output, initially `high`.
    ///
    /// # Panics
    ///
    /// Panics in debug builds if `pin` has no `gpio_cfg` register.
    pub fn new(pin: u8, high: bool) -> Self {
        configure_output(pin, high);
        Self { pin }
    }
}

/// Configures any pad as a software GPIO push-pull output.
pub(crate) fn configure_output(pin: u8, high: bool) {
    debug_assert!(pin <= MAX_PIN, "BL616 has pads 0..=45");
    let mut value = read_cfg(pin);
    value &= !(0x1F << FUNC_SHIFT);
    value |= FUNC_GPIO << FUNC_SHIFT;
    value &= !(0x3 << MODE_SHIFT); // mode 0: software GPIO
    value |= IE | SMT | INT_MASK_BIT | OE | (1 << DRV_SHIFT);
    value &= !(PU | PD);
    if high {
        value |= O;
    } else {
        value &= !O;
    }
    write_cfg(pin, value);
}

/// Configures any pad as a software GPIO input.
pub(crate) fn configure_input(pin: u8, pull: Pull) {
    debug_assert!(pin <= MAX_PIN, "BL616 has pads 0..=45");
    let mut value = read_cfg(pin);
    value &= !(0x1F << FUNC_SHIFT);
    value |= FUNC_GPIO << FUNC_SHIFT;
    value &= !(0x3 << MODE_SHIFT); // mode 0: software GPIO
    value |= IE | SMT | INT_MASK_BIT;
    value &= !(OE | PU | PD);
    match pull {
        Pull::None => {}
        Pull::Up => value |= PU,
        Pull::Down => value |= PD,
    }
    write_cfg(pin, value);
}

/// Drives an output pad configured by [`configure_output`].
pub(crate) fn set_output(pin: u8, high: bool) {
    let value = read_cfg(pin);
    let value = if high { value | O } else { value & !O };
    write_cfg(pin, value);
}

/// Routes any pad to a peripheral function (`func_sel`, e.g. 1 = SPI0,
/// 5 = I2C0, 7 = UART, 11 = software GPIO) with the standard input/schmitt
/// /drive settings used by the other BL616 drivers.
pub(crate) fn configure_peripheral(pin: u8, func: u32) {
    debug_assert!(pin <= MAX_PIN, "BL616 has pads 0..=45");
    let mut value = read_cfg(pin);
    value &= !(0x1F << FUNC_SHIFT);
    value |= func << FUNC_SHIFT;
    value &= !(0x3 << MODE_SHIFT);
    value |= 1 << MODE_SHIFT; // mode 1: peripheral function
    value |= IE | SMT | INT_MASK_BIT | (1 << DRV_SHIFT);
    write_cfg(pin, value);
}

impl Output {
    /// Drives the pad high or low (inherent shortcut for the
    /// [`OutputPin`] methods).
    pub fn set_high(&mut self) {
        set_output(self.pin, true);
    }

    /// Drives the pad low.
    pub fn set_low(&mut self) {
        set_output(self.pin, false);
    }

    /// Reads back the pad input value (the pin level for a push-pull
    /// output, as the pad loops its drive back into the input register).
    pub fn read_back(&self) -> bool {
        read_cfg(self.pin) & I != 0
    }
}

impl ErrorType for Output {
    type Error = Infallible;
}

impl OutputPin for Output {
    fn set_low(&mut self) -> Result<(), Self::Error> {
        set_output(self.pin, false);
        Ok(())
    }

    fn set_high(&mut self) -> Result<(), Self::Error> {
        set_output(self.pin, true);
        Ok(())
    }
}

/// Software GPIO input.
#[derive(Clone, Copy, Debug)]
pub struct Input {
    pin: u8,
}

impl Input {
    /// Configures `pin` as an input with the given pull resistor.
    pub fn new(pin: u8, pull: Pull) -> Self {
        configure_input(pin, pull);
        Self { pin }
    }

    /// Reads the current pin level.
    pub fn is_high(&self) -> bool {
        read_cfg(self.pin) & I != 0
    }

    /// Reads the current pin level.
    pub fn is_low(&self) -> bool {
        !self.is_high()
    }
}

impl ErrorType for Input {
    type Error = Infallible;
}

impl InputPin for Input {
    fn is_high(&mut self) -> Result<bool, Self::Error> {
        Ok((*self).is_high())
    }

    fn is_low(&mut self) -> Result<bool, Self::Error> {
        Ok((*self).is_low())
    }
}

impl Input {
    /// Configures and unmasks the GPIO interrupt for this pin.
    ///
    /// Clears any pending status before unmasking. The shared `GPIO_INT0`
    /// CLIC line must be handled/bound separately when using async waits.
    pub fn enable_interrupt(&self, mode: InterruptMode) {
        let mut value = read_cfg(self.pin);
        value &= !INT_MODE_MASK;
        value |= (mode as u32) << INT_MODE_SHIFT;
        value &= !INT_MASK_BIT;
        value |= INT_CLR;
        write_cfg(self.pin, value);
        value &= !INT_CLR;
        write_cfg(self.pin, value);
    }

    /// Masks the GPIO interrupt for this pin.
    pub fn disable_interrupt(&self) {
        let mut value = read_cfg(self.pin);
        value |= INT_MASK_BIT;
        write_cfg(self.pin, value);
    }

    /// Clears a pending GPIO interrupt status for this pin.
    pub fn clear_interrupt(&self) {
        let mut value = read_cfg(self.pin);
        value |= INT_CLR;
        write_cfg(self.pin, value);
        value &= !INT_CLR;
        write_cfg(self.pin, value);
    }

    /// Returns whether the GPIO interrupt status is pending for this pin.
    pub fn is_interrupt_pending(&self) -> bool {
        read_cfg(self.pin) & INT_STAT != 0
    }
}

#[cfg(feature = "_clic")]
mod irq {
    use core::cell::RefCell;
    use core::sync::atomic::{AtomicU32, Ordering};
    use core::task::{Poll, Waker};

    use super::{INT_CLR, INT_STAT, MAX_PIN, read_cfg, write_cfg};

    static IRQ_WAKER: critical_section::Mutex<RefCell<Option<Waker>>> =
        critical_section::Mutex::new(RefCell::new(None));
    static PENDING_LO: AtomicU32 = AtomicU32::new(0);
    static PENDING_HI: AtomicU32 = AtomicU32::new(0);

    fn take_waker() -> Option<Waker> {
        critical_section::with(|cs| IRQ_WAKER.borrow(cs).borrow_mut().take())
    }

    fn take_pending(pin: u8) -> bool {
        if pin < 32 {
            let bit = 1u32 << pin;
            (PENDING_LO.fetch_and(!bit, Ordering::SeqCst) & bit) != 0
        } else {
            let bit = 1u32 << (pin - 32);
            (PENDING_HI.fetch_and(!bit, Ordering::SeqCst) & bit) != 0
        }
    }

    fn set_pending(pin: u8) {
        if pin < 32 {
            PENDING_LO.fetch_or(1u32 << pin, Ordering::SeqCst);
        } else {
            PENDING_HI.fetch_or(1u32 << (pin - 32), Ordering::SeqCst);
        }
    }

    /// GPIO_INT0 CLIC handler: clears pending pin statuses and wakes waiter.
    pub(crate) extern "C" fn handle_irq() {
        let mut any = false;
        for pin in 0..=MAX_PIN {
            let value = read_cfg(pin);
            if value & INT_STAT != 0 {
                set_pending(pin);
                let mut v = value | INT_CLR;
                write_cfg(pin, v);
                v &= !INT_CLR;
                write_cfg(pin, v);
                any = true;
            }
        }
        if any {
            if let Some(waker) = take_waker() {
                waker.wake();
            }
        }
    }

    impl super::Input {
        /// Waits asynchronously for an interrupt event on this pin.
        ///
        /// Enables the pin interrupt in `mode` and parks on the shared
        /// `GPIO_INT0` CLIC line until this pin's status becomes pending.
        pub async fn wait_for_interrupt(&mut self, mode: super::InterruptMode) {
            use crate::interrupt::{self, ExternalInterrupt, Priority};
            interrupt::bind(ExternalInterrupt::GPIO_INT0, handle_irq, Priority::DEFAULT);
            let _ = take_pending(self.pin);
            self.clear_interrupt();
            self.enable_interrupt(mode);
            core::future::poll_fn(|cx| {
                if take_pending(self.pin) || self.is_interrupt_pending() {
                    self.clear_interrupt();
                    let _ = take_pending(self.pin);
                    let _ = take_waker();
                    return Poll::Ready(());
                }
                critical_section::with(|cs| {
                    *IRQ_WAKER.borrow(cs).borrow_mut() = Some(cx.waker().clone());
                });
                if take_pending(self.pin) || self.is_interrupt_pending() {
                    self.clear_interrupt();
                    let _ = take_pending(self.pin);
                    let _ = take_waker();
                    return Poll::Ready(());
                }
                Poll::Pending
            })
            .await;
        }
    }
}

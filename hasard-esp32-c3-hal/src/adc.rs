//! ADC1 one-shot driver for ESP32-C3.
//!
//! Single, software-triggered conversions on the digital SAR controller
//! (`APB_SARADC`), following the same register sequence as `esp-hal`: force
//! the SAR clocks on in `CTRL`, arm one channel in `ONETIME_SAMPLE`, pulse
//! `saradc_onetime_start`, then wait for the `ADC1_DONE` interrupt bit.
//!
//! * Channels 0-5 are GPIO0-GPIO5. Call [`configure_analog_pin`] for the pin
//!   once before reading it (floating GPIO input, no pull-ups).
//! * [`Adc::read_raw`] is blocking (spin budget, [`Error::Timeout`] if the
//!   conversion never completes). [`Adc::read_raw_async`] is the async
//!   counterpart; with the `adc-irq` feature it sleeps on the `APB_ADC`
//!   interrupt instead of polling, exactly like `spi-irq` — and, as there,
//!   it then has no timeout budget: race it against your own timeout if a
//!   lost completion interrupt must not hang the task.
//! * [`Adc::read_mv`] converts linearly with the nominal full-scale of the
//!   configured attenuation. It is **not** calibrated (no eFuse curve
//!   fitting): treat the result as an estimate. [`Adc::read_raw`] is exact.
//! * Only one [`Adc`] instance may exist at a time; a second one returns
//!   [`Error::InUse`]. Dropping it releases the peripheral clock.

use core::fmt;
use core::sync::atomic::{AtomicBool, Ordering};

#[cfg(not(feature = "adc-irq"))]
use core::future::poll_fn;
use core::hint::spin_loop;
use core::task::Poll;

use crate::pac;

const SPIN_BUDGET: usize = 2_000_000;
const DATA_MASK: u32 = 0xFFF;

/// Guards against several [`Adc`] instances (see `spi::IN_USE`).
static IN_USE: AtomicBool = AtomicBool::new(false);

fn acquire() -> Result<(), Error> {
    if IN_USE.load(Ordering::Acquire) {
        return Err(Error::InUse);
    }
    IN_USE.store(true, Ordering::Release);
    Ok(())
}

fn regs() -> pac::APB_SARADC {
    unsafe { pac::APB_SARADC::steal() }
}

/// ADC1 input channel. On ESP32-C3 every ADC1 channel is a GPIO.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum Channel {
    /// GPIO0.
    Gpio0 = 0,
    /// GPIO1.
    Gpio1 = 1,
    /// GPIO2.
    Gpio2 = 2,
    /// GPIO3.
    Gpio3 = 3,
    /// GPIO4.
    Gpio4 = 4,
    /// GPIO5.
    Gpio5 = 5,
}

impl Channel {
    /// Channel for a GPIO number, if it is an ADC1 pin.
    pub const fn from_gpio(pin: u8) -> Option<Self> {
        match pin {
            0 => Some(Self::Gpio0),
            1 => Some(Self::Gpio1),
            2 => Some(Self::Gpio2),
            3 => Some(Self::Gpio3),
            4 => Some(Self::Gpio4),
            5 => Some(Self::Gpio5),
            _ => None,
        }
    }

    /// GPIO number of this channel.
    pub const fn gpio(self) -> u8 {
        self as u8
    }

    const fn code(self) -> u8 {
        self as u8
    }
}

/// Puts a GPIO in analog ADC-input mode (floating, no pull-up/pull-down),
/// as `esp-hal` does for RISC-V analog pins.
///
/// Returns [`Error::InvalidArgument`] for a pin that is not an ADC1 input.
pub fn configure_analog_pin(pin: u8) -> Result<(), Error> {
    Channel::from_gpio(pin).ok_or(Error::InvalidArgument)?;
    let io_mux = unsafe { pac::IO_MUX::steal() };
    io_mux
        .gpio(pin as usize)
        .modify(|_, w| unsafe {
            w.mcu_sel().bits(1);
            w.fun_ie().clear_bit();
            w.fun_wpu().clear_bit();
            w.fun_wpd().clear_bit();
            w
        });
    Ok(())
}

/// Input attenuation. Larger attenuation, larger measurable range.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum Attenuation {
    /// 0 dB, nominal full scale 800 mV.
    Db0 = 0,
    /// 2.5 dB, nominal full scale 1000 mV.
    Db2p5 = 1,
    /// 6 dB, nominal full scale 1300 mV.
    Db6 = 2,
    /// 11 dB, nominal full scale 2600 mV. Most of the 3.3 V rail is reachable.
    Db11 = 3,
}

impl Attenuation {
    const fn code(self) -> u8 {
        self as u8
    }

    /// Nominal full-scale input in millivolts (uncalibrated, see module docs).
    pub const fn full_scale_mv(self) -> u32 {
        match self {
            Self::Db0 => 800,
            Self::Db2p5 => 1000,
            Self::Db6 => 1300,
            Self::Db11 => 2600,
        }
    }
}

/// ADC configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Config {
    pub attenuation: Attenuation,
}

impl Config {
    pub const fn new() -> Self {
        Self {
            attenuation: Attenuation::Db11,
        }
    }

    #[must_use]
    pub const fn attenuation(mut self, attenuation: Attenuation) -> Self {
        self.attenuation = attenuation;
        self
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::new()
    }
}

/// ADC driver errors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Error {
    /// Invalid pin passed to [`configure_analog_pin`].
    InvalidArgument,
    /// The conversion did not complete within the spin budget.
    Timeout,
    /// An [`Adc`] instance already exists.
    InUse,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidArgument => "invalid ADC pin",
            Self::Timeout => "ADC conversion timed out",
            Self::InUse => "ADC1 is already in use",
        })
    }
}

impl core::error::Error for Error {}

/// ESP32-C3 ADC1, one-shot conversions.
///
/// Configure the pin with [`configure_analog_pin`] first, then read:
/// `adc.read_raw(Channel::Gpio0)` (0..=4095) or `adc.read_mv(...)`.
pub struct Adc {
    attenuation: Attenuation,
}

impl Adc {
    /// Enables the ADC1 clock, resets the peripheral and forces the SAR
    /// blocks on (the reset-state trail `esp-hal` leaves for one-shot mode).
    pub fn new(config: Config) -> Result<Self, Error> {
        acquire()?;
        let adc = Self {
            attenuation: config.attenuation,
        };
        adc.enable_peripheral();
        regs().ctrl().modify(|_, w| unsafe {
            w.saradc_start_force().set_bit();
            w.saradc_start().set_bit();
            w.saradc_sar_clk_gated().set_bit();
            w.saradc_xpd_sar_force().bits(0b11);
            w
        });

        #[cfg(feature = "adc-irq")]
        irq::bind();

        Ok(adc)
    }

    fn enable_peripheral(&self) {
        let system = unsafe { pac::SYSTEM::steal() };
        system
            .perip_clk_en0()
            .modify(|_, w| w.apb_saradc_clk_en().set_bit());
        system
            .perip_rst_en0()
            .modify(|_, w| w.apb_saradc_rst().set_bit());
        system
            .perip_rst_en0()
            .modify(|_, w| w.apb_saradc_rst().clear_bit());
    }

    /// Arms one conversion of `channel` and starts it.
    fn start_conversion(&self, channel: Channel) {
        // Drop any stale completion flag from an earlier conversion.
        regs().int_clr().write(|w| w.apb_saradc1_done_int_clr().set_bit());
        #[cfg(feature = "adc-irq")]
        irq::reset();

        regs().onetime_sample().modify(|_, w| unsafe {
            w.saradc1_onetime_sample().set_bit();
            w.saradc_onetime_channel().bits(channel.code());
            w.saradc_onetime_atten().bits(self.attenuation.code());
            w.saradc_onetime_start().set_bit();
            w
        });
    }

    fn is_done() -> bool {
        regs().int_raw().read().apb_saradc1_done_int_raw().bit_is_set()
    }

    /// Stops the conversion engine and returns the 12-bit result.
    fn finish_conversion() -> u16 {
        let data = regs().sar1data_status().read().apb_saradc1_data().bits() & DATA_MASK;
        regs().int_clr().write(|w| w.apb_saradc1_done_int_clr().set_bit());
        regs()
            .onetime_sample()
            .modify(|_, w| w.saradc_onetime_start().clear_bit());
        data as u16
    }

    /// Aborts a conversion that will never be read (timeout path).
    fn abort_conversion(&self) {
        regs().onetime_sample().modify(|_, w| w.saradc_onetime_start().clear_bit());
        regs().int_clr().write(|w| w.apb_saradc1_done_int_clr().set_bit());
        #[cfg(feature = "adc-irq")]
        irq::disarm();
    }

    /// Blocking one-shot read. Returns the raw 12-bit value (0..=4095).
    pub fn read_raw(&mut self, channel: Channel) -> Result<u16, Error> {
        self.start_conversion(channel);
        for _ in 0..SPIN_BUDGET {
            if Self::is_done() {
                return Ok(Self::finish_conversion());
            }
            spin_loop();
        }
        self.abort_conversion();
        Err(Error::Timeout)
    }

    /// Blocking one-shot read converted to millivolts against the nominal
    /// full scale of the configured attenuation (uncalibrated estimate).
    pub fn read_mv(&mut self, channel: Channel) -> Result<u32, Error> {
        let raw = self.read_raw(channel)? as u32;
        Ok(raw * self.attenuation.full_scale_mv() / DATA_MASK)
    }

    /// Async one-shot read. Polls the done bit cooperatively, or sleeps on
    /// the `APB_ADC` interrupt with the `adc-irq` feature.
    pub async fn read_raw_async(&mut self, channel: Channel) -> Result<u16, Error> {
        self.start_conversion(channel);
        self.wait_done_async().await?;
        Ok(Self::finish_conversion())
    }

    /// Async [`read_mv`](Self::read_mv).
    pub async fn read_mv_async(&mut self, channel: Channel) -> Result<u32, Error> {
        let raw = self.read_raw_async(channel).await? as u32;
        Ok(raw * self.attenuation.full_scale_mv() / DATA_MASK)
    }

    async fn wait_done_async(&mut self) -> Result<(), Error> {
        #[cfg(feature = "adc-irq")]
        {
            irq::IrqWait::new().await
        }
        #[cfg(not(feature = "adc-irq"))]
        {
            let mut polls = 0usize;
            match poll_fn(|cx| {
                if Self::is_done() {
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
            {
                Ok(()) => Ok(()),
                Err(e) => {
                    self.abort_conversion();
                    Err(e)
                }
            }
        }
    }
}

impl Drop for Adc {
    fn drop(&mut self) {
        #[cfg(feature = "adc-irq")]
        irq::disarm();

        let system = unsafe { pac::SYSTEM::steal() };
        system
            .perip_clk_en0()
            .modify(|_, w| w.apb_saradc_clk_en().clear_bit());

        IN_USE.store(false, Ordering::Release);
    }
}

/// Interrupt-driven completion (feature `adc-irq`), mirroring `spi::irq`:
/// the handler clears and masks `ADC1_DONE` and wakes the waiting task; it
/// never reads the data register.
#[cfg(feature = "adc-irq")]
mod irq {
    use super::*;
    use crate::interrupt::{self, Interrupt, Priority};
    use core::cell::RefCell;
    use core::future::Future;
    use core::pin::Pin;
    use core::task::{Context, Waker};
    use critical_section::Mutex;

    struct IrqState {
        done: bool,
        waker: Option<Waker>,
    }

    static STATE: Mutex<RefCell<IrqState>> = Mutex::new(RefCell::new(IrqState {
        done: false,
        waker: None,
    }));

    /// Binds the `APB_ADC` handler. `ADC1_DONE` stays masked until a wait arms it.
    pub(super) fn bind() {
        interrupt::bind(Interrupt::APB_ADC, adc_interrupt_handler, Priority::P1);
    }

    /// Clears any stale completion before a new conversion starts.
    pub(super) fn reset() {
        critical_section::with(|cs| {
            STATE.borrow_ref_mut(cs).done = false;
        });
        regs().int_clr().write(|w| w.apb_saradc1_done_int_clr().set_bit());
    }

    /// Masks `ADC1_DONE`, clears its raw flag and forgets the waker/event.
    pub(super) fn disarm() {
        critical_section::with(|cs| {
            regs().int_ena().modify(|_, w| w.apb_saradc1_done_int_clr().clear_bit());
            regs()
                .int_clr()
                .write(|w| w.apb_saradc1_done_int_clr().set_bit());
            let mut state = STATE.borrow_ref_mut(cs);
            state.done = false;
            state.waker = None;
        });
    }

    /// `APB_ADC` interrupt handler.
    extern "C" fn adc_interrupt_handler() {
        critical_section::with(|cs| {
            let r = regs();
            if r.int_st().read().apb_saradc1_done_int_clr().bit_is_clear() {
                return;
            }
            r.int_clr().write(|w| w.apb_saradc1_done_int_clr().set_bit());
            r.int_ena().modify(|_, w| w.apb_saradc1_done_int_clr().clear_bit());
            let mut state = STATE.borrow_ref_mut(cs);
            state.done = true;
            if let Some(waker) = state.waker.take() {
                waker.wake();
            }
        });
    }

    /// Future that completes when the armed conversion finishes.
    pub(super) struct IrqWait;

    impl IrqWait {
        pub(super) fn new() -> Self {
            Self
        }
    }

    impl Future for IrqWait {
        type Output = Result<(), Error>;

        fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
            // Fast path + arming-race re-check, as in `spi::irq`.
            if Adc::is_done() {
                disarm();
                return Poll::Ready(Ok(()));
            }

            let done = critical_section::with(|cs| {
                let mut state = STATE.borrow_ref_mut(cs);
                if state.done {
                    state.done = false;
                    true
                } else {
                    match &state.waker {
                        Some(w) if w.will_wake(cx.waker()) => {}
                        _ => state.waker = Some(cx.waker().clone()),
                    }
                    regs().int_ena().modify(|_, w| w.apb_saradc1_done_int_clr().set_bit());
                    false
                }
            });

            if done || Adc::is_done() {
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

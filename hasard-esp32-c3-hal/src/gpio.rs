//! Minimal GPIO support for ESP32-C3.

use core::marker::PhantomData;

use crate::pac;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Level {
    Low,
    High,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pull {
    None,
    Up,
    Down,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum DriveMode {
    PushPull,
    OpenDrain,
}

pub struct Pin<const NUMBER: u8> {
    _private: PhantomData<()>,
}

impl<const NUMBER: u8> Default for Pin<NUMBER> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const NUMBER: u8> Pin<NUMBER> {
    pub fn new() -> Self {
        assert!(NUMBER < 22, "ESP32-C3 exposes GPIO0 through GPIO21");
        Self { _private: PhantomData }
    }

    fn gpio() -> pac::GPIO {
        unsafe { pac::GPIO::steal() }
    }

    pub fn set_as_output(&mut self) {
        let gpio = Self::gpio();
        unsafe {
            gpio.enable_w1ts().write(|w| w.enable_w1ts().bits(1 << NUMBER));
        }
    }

    pub fn set_as_input(&mut self) {
        let gpio = Self::gpio();
        unsafe {
            gpio.enable_w1tc().write(|w| w.enable_w1tc().bits(1 << NUMBER));
        }
    }

    pub fn set_pull(&mut self, pull: Pull) {
        let io_mux = unsafe { pac::IO_MUX::steal() };
        io_mux.gpio(NUMBER as usize).modify(|_, w| {
            match pull {
                Pull::None => {
                    w.fun_wpu().clear_bit();
                    w.fun_wpd().clear_bit();
                }
                Pull::Up => {
                    w.fun_wpu().set_bit();
                    w.fun_wpd().clear_bit();
                }
                Pull::Down => {
                    w.fun_wpu().clear_bit();
                    w.fun_wpd().set_bit();
                }
            }
            w
        });
    }

    pub fn set_drive_mode(&mut self, mode: DriveMode) {
        let gpio = Self::gpio();
        gpio.pin(NUMBER as usize).modify(|_, w| match mode {
            DriveMode::PushPull => w.pad_driver().clear_bit(),
            DriveMode::OpenDrain => w.pad_driver().set_bit(),
        });
    }

    pub fn set_high(&mut self) {
        let gpio = Self::gpio();
        unsafe {
            gpio.out_w1ts().write(|w| w.out_w1ts().bits(1 << NUMBER));
        }
    }

    pub fn set_low(&mut self) {
        let gpio = Self::gpio();
        unsafe {
            gpio.out_w1tc().write(|w| w.out_w1tc().bits(1 << NUMBER));
        }
    }

    pub fn set_level(&mut self, level: Level) {
        match level {
            Level::Low => self.set_low(),
            Level::High => self.set_high(),
        }
    }

    pub fn is_high(&mut self) -> bool {
        let gpio = Self::gpio();
        gpio.in_().read().data_next().bits() & (1 << NUMBER) != 0
    }

    pub fn is_low(&mut self) -> bool {
        !self.is_high()
    }
}

pub type Gpio0 = Pin<0>;
pub type Gpio1 = Pin<1>;
pub type Gpio2 = Pin<2>;
pub type Gpio3 = Pin<3>;
pub type Gpio4 = Pin<4>;
pub type Gpio5 = Pin<5>;
pub type Gpio8 = Pin<8>;
pub type Gpio9 = Pin<9>;
pub type Gpio10 = Pin<10>;
pub type Gpio18 = Pin<18>;
pub type Gpio19 = Pin<19>;

/// GPIO interrupt trigger.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum Event {
    RisingEdge = 1,
    FallingEdge = 2,
    AnyEdge = 3,
    LowLevel = 4,
    HighLevel = 5,
}

/// GPIO input pin.
pub struct Input<const N: u8> {
    pin: Pin<N>,
}

impl<const N: u8> Input<N> {
    /// Configures `pin` as an input with the given pull.
    pub fn new(mut pin: Pin<N>, pull: Pull) -> Self {
        pin.set_as_input();
        pin.set_pull(pull);
        Self { pin }
    }

    pub fn is_high(&self) -> bool {
        let gpio = unsafe { crate::pac::GPIO::steal() };
        gpio.in_().read().data_next().bits() & (1 << N) != 0
    }

    pub fn is_low(&self) -> bool {
        !self.is_high()
    }

    /// Returns the underlying pin.
    pub fn into_pin(self) -> Pin<N> {
        self.pin
    }
}

#[cfg(feature = "gpio-irq")]
impl<const N: u8> Input<N> {
    pub async fn wait_for_high(&mut self) {
        self.wait_for(Event::HighLevel).await;
    }

    pub async fn wait_for_low(&mut self) {
        self.wait_for(Event::LowLevel).await;
    }

    pub async fn wait_for_rising_edge(&mut self) {
        self.wait_for(Event::RisingEdge).await;
    }

    pub async fn wait_for_falling_edge(&mut self) {
        self.wait_for(Event::FallingEdge).await;
    }

    pub async fn wait_for_any_edge(&mut self) {
        self.wait_for(Event::AnyEdge).await;
    }

    pub async fn wait_for(&mut self, event: Event) {
        irq::PinWait::new(N, event).await
    }
}

#[cfg(feature = "gpio-irq")]
mod irq {
    use super::Event;
    use crate::interrupt::{self, Interrupt, Priority};
    use crate::pac;
    use core::cell::RefCell;
    use core::future::Future;
    use core::pin::Pin as FutPin;
    use core::sync::atomic::{AtomicBool, Ordering};
    use core::task::{Context, Poll, Waker};
    use critical_section::Mutex;

    struct PinState {
        fired: bool,
        waker: Option<Waker>,
    }

    impl PinState {
        const fn new() -> Self {
            Self {
                fired: false,
                waker: None,
            }
        }
    }

    static STATE: Mutex<RefCell<[PinState; 22]>> =
        Mutex::new(RefCell::new([const { PinState::new() }; 22]));
    static BOUND: AtomicBool = AtomicBool::new(false);

    fn bind_once() {
        if BOUND.load(Ordering::Acquire) {
            return;
        }
        interrupt::bind(Interrupt::GPIO, gpio_interrupt_handler, Priority::P1);
        BOUND.store(true, Ordering::Release);
    }

    fn gpio() -> pac::GPIO {
        unsafe { pac::GPIO::steal() }
    }

    fn clear_status(pin: u8) {
        unsafe {
            gpio().status_w1tc().write(|w| w.bits(1u32 << pin));
        }
    }

    fn disarm(pin: u8) {
        let g = gpio();
        g.pin(pin as usize).modify(|_, w| unsafe { w.int_ena().bits(0) });
        clear_status(pin);
    }

    fn arm(pin: u8, event: Event) {
        let g = gpio();
        clear_status(pin);
        g.pin(pin as usize).modify(|_, w| unsafe {
            w.int_type().bits(event as u8);
            w.int_ena().bits(1); // CPU interrupt (bit 13)
            w
        });
    }

    fn level_active(pin: u8, event: Event) -> bool {
        let high = gpio().in_().read().data_next().bits() & (1u32 << pin) != 0;
        match event {
            Event::HighLevel => high,
            Event::LowLevel => !high,
            _ => false,
        }
    }

    extern "C" fn gpio_interrupt_handler() {
        critical_section::with(|cs| {
            let g = gpio();
            let status = g.status().read().bits() & ((1u32 << 22) - 1);
            if status == 0 {
                return;
            }
            unsafe {
                g.status_w1tc().write(|w| w.bits(status));
            }
            let mut st = STATE.borrow_ref_mut(cs);
            let mut bits = status;
            while bits != 0 {
                let n = bits.trailing_zeros() as usize;
                bits &= !(1u32 << n);
                if n < 22 {
                    g.pin(n).modify(|_, w| unsafe { w.int_ena().bits(0) });
                    st[n].fired = true;
                    if let Some(w) = st[n].waker.take() {
                        w.wake();
                    }
                }
            }
        });
    }

    pub(super) struct PinWait {
        pin: u8,
        event: Event,
    }

    impl PinWait {
        pub(super) fn new(pin: u8, event: Event) -> Self {
            bind_once();
            Self { pin, event }
        }
    }

    impl Future for PinWait {
        type Output = ();

        fn poll(self: FutPin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
            let pin = self.pin as usize;
            let event = self.event;

            // Fast path: edge already fired, or level already active.
            if matches!(event, Event::HighLevel | Event::LowLevel) {
                if level_active(self.pin, event) {
                    disarm(self.pin);
                    return Poll::Ready(());
                }
            } else {
                let fired = critical_section::with(|cs| {
                    let mut st = STATE.borrow_ref_mut(cs);
                    if st[pin].fired {
                        st[pin].fired = false;
                        true
                    } else {
                        false
                    }
                });
                if fired {
                    disarm(self.pin);
                    return Poll::Ready(());
                }
            }

            critical_section::with(|cs| {
                let mut st = STATE.borrow_ref_mut(cs);
                match &st[pin].waker {
                    Some(w) if w.will_wake(cx.waker()) => {}
                    _ => st[pin].waker = Some(cx.waker().clone()),
                }
                if !matches!(event, Event::HighLevel | Event::LowLevel) {
                    st[pin].fired = false;
                }
            });

            arm(self.pin, event);

            // Re-check to close the arming race.
            if matches!(event, Event::HighLevel | Event::LowLevel) {
                if level_active(self.pin, event) {
                    disarm(self.pin);
                    return Poll::Ready(());
                }
            } else {
                let fired = critical_section::with(|cs| {
                    let g = gpio();
                    let status = g.status().read().bits();
                    let mut st = STATE.borrow_ref_mut(cs);
                    if st[pin].fired || (status & (1u32 << pin)) != 0 {
                        st[pin].fired = false;
                        g.pin(self.pin as usize)
                            .modify(|_, w| unsafe { w.int_ena().bits(0) });
                        unsafe {
                            g.status_w1tc().write(|w| w.bits(1u32 << self.pin));
                        }
                        true
                    } else {
                        false
                    }
                });
                if fired {
                    return Poll::Ready(());
                }
            }

            Poll::Pending
        }
    }

    impl Drop for PinWait {
        fn drop(&mut self) {
            disarm(self.pin);
            critical_section::with(|cs| {
                let mut st = STATE.borrow_ref_mut(cs);
                let s = &mut st[self.pin as usize];
                s.fired = false;
                s.waker = None;
            });
        }
    }
}

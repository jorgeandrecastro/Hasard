use crate::RegExt;
use core::marker::PhantomData;
use core::mem::ManuallyDrop;

use super::Instance;
use super::instance::pin_offset;
use crate::gpio::{self, Drive, Flex, Pull, SlewRate};
use crate::peripherals;

/// Type representing a PIO pin.
pub struct Pin<'l, PIO: Instance> {
    /// Never dropped: the pin stays connected to the PIO for as long as its state machines may
    /// use it, see [`Common::make_pio_pin()`](super::Common::make_pio_pin).
    pin: ManuallyDrop<Flex<'l>>,
    pio: PhantomData<PIO>,
}

impl<'l, PIO: Instance> Pin<'l, PIO> {
    pub(super) fn new(pin: Flex<'l>) -> Self {
        Self {
            pin: ManuallyDrop::new(pin),
            pio: PhantomData,
        }
    }

    /// Set the pin's drive strength.
    #[inline]
    pub fn set_drive_strength(&mut self, strength: Drive) {
        self.pin.set_drive_strength(strength)
    }

    /// Set the pin's slew rate.
    #[inline]
    pub fn set_slew_rate(&mut self, slew_rate: SlewRate) {
        self.pin.set_slew_rate(slew_rate)
    }

    /// Set the pin's pull.
    #[inline]
    pub fn set_pull(&mut self, pull: Pull) {
        self.pin.set_pull(pull)
    }

    /// Set the pin's schmitt trigger.
    #[inline]
    pub fn set_schmitt(&mut self, enable: bool) {
        self.pin.set_schmitt(enable)
    }

    /// Configure the output logic inversion of this pin.
    #[inline]
    pub fn set_output_inversion(&mut self, invert: bool) {
        self.pin.set_output_inversion(invert)
    }

    /// Configure the output enable inversion of this pin
    #[inline]
    pub fn set_output_enable_inversion(&mut self, invert: bool) {
        self.pin.set_output_enable_inversion(invert)
    }

    /// Set the pin's input sync bypass.
    ///
    /// Prefer [`Config::set_input_sync_bypass`](super::Config::set_input_sync_bypass):
    /// `input_sync_bypass` is indexed relative to the PIO's `GPIOBASE`, which is only
    /// established by [`StateMachine::set_config`](super::StateMachine::set_config).
    /// If calling this directly (e.g. to clear a bypass), do so after configuring the
    /// state machine.
    ///
    /// Panics if the pin is outside the PIO's current `GPIOBASE` window.
    pub fn set_input_sync_bypass(&mut self, bypass: bool) {
        let mask = 1u32 << pin_offset::<PIO>(self.pin());
        if bypass {
            PIO::PIO.input_sync_bypass().write_set(|w| *w = mask);
        } else {
            PIO::PIO.input_sync_bypass().write_clear(|w| *w = mask);
        }
    }

    /// Set the pin's input inversion.
    pub fn set_input_inversion(&mut self, invert: bool) {
        self.pin.set_input_inversion(invert)
    }

    /// Get the underlying pin number.
    pub fn pin(&self) -> u8 {
        self.pin.pin_number().pin()
    }
}

pub(super) fn assert_consecutive<PIO: Instance>(pins: &[&Pin<PIO>]) {
    for (p1, p2) in pins.iter().zip(pins.iter().skip(1)) {
        // purposely does not allow wrap-around because we can't claim pins 30 and 31.
        assert!(p1.pin() + 1 == p2.pin(), "pins must be consecutive");
    }
}

/// PIO pin.
pub trait PioPin: gpio::Pin {}

macro_rules! impl_pio_pin {
    ($( $pin:ident, )*) => {
        $(
            impl PioPin for peripherals::$pin {}
        )*
    };
}

impl_pio_pin! {
    PIN_0, PIN_1, PIN_2, PIN_3, PIN_4, PIN_5, PIN_6, PIN_7,
    PIN_8, PIN_9, PIN_10, PIN_11, PIN_12, PIN_13, PIN_14, PIN_15,
    PIN_16, PIN_17, PIN_18, PIN_19, PIN_20, PIN_21, PIN_22, PIN_23,
    PIN_24, PIN_25, PIN_26, PIN_27, PIN_28, PIN_29,
}

#[cfg(feature = "rp235xb")]
impl_pio_pin! {
    PIN_30, PIN_31, PIN_32, PIN_33, PIN_34, PIN_35, PIN_36, PIN_37,
    PIN_38, PIN_39, PIN_40, PIN_41, PIN_42, PIN_43, PIN_44, PIN_45,
    PIN_46, PIN_47,
}

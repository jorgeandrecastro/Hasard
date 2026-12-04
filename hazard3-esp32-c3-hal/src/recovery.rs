//! I2C bus clear (the "9 clock pulses" recovery).
//!
//! If a slave was interrupted in the middle of a byte (glitch, MCU reset
//! during a transfer, aborted transaction) it may keep SDA low and wait for
//! clocks that never come. No controller reset can fix that: the stuck line
//! belongs to the slave. The standard remedy (I2C spec, UM10204 §3.1.16) is to
//! clock SCL up to 9 times until the slave releases SDA, then issue a STOP.
//!
//! The pads are temporarily taken over as plain GPIOs with an open-drain
//! emulation (output latch = 0, line driven low by enabling the output,
//! released by disabling it), so the I2C controller is decoupled from the bus
//! while this runs.

use core::hint::black_box;

use crate::pac;

/// Maximum number of SCL pulses (a byte plus its ACK bit).
const MAX_PULSES: u8 = 9;
/// Spin iterations per half SCL period.
///
/// Roughly 5-10 µs at 160 MHz, which gives an SCL well under 100 kHz, slow
/// enough for any slave. Not calibrated: only the order of magnitude matters.
const HALF_PERIOD_SPINS: u32 = 400;
/// Spin iterations to wait for a slave stretching the clock before giving up.
const STRETCH_SPINS: u32 = 50_000;
/// GPIO matrix input/output index meaning "plain GPIO" (`SIG_GPIO_OUT_IDX`).
const SIMPLE_GPIO_OUT: u8 = 128;

#[inline(never)]
fn spin(n: u32) {
    for i in 0..n {
        black_box(i);
    }
}

fn half_period() {
    spin(HALF_PERIOD_SPINS);
}

/// Frees a stuck bus. Returns `true` if SDA is high when it is done.
///
/// Cheap when the bus is fine: SDA is sampled once and the function returns
/// without generating any pulse. On return both lines are released; the caller
/// then routes the pads back to the I2C controller.
pub(super) fn bus_clear(scl: u8, sda: u8, pullups: bool) -> bool {
    let gpio = unsafe { pac::GPIO::steal() };
    let io_mux = unsafe { pac::IO_MUX::steal() };
    let scl_bit = 1u32 << scl;
    let sda_bit = 1u32 << sda;
    let both = scl_bit | sda_bit;

    let drive_low = |bit: u32| gpio.enable_w1ts().write(|w| unsafe { w.bits(bit) });
    let release = |bit: u32| gpio.enable_w1tc().write(|w| unsafe { w.bits(bit) });
    let level = |bit: u32| gpio.in_().read().bits() & bit != 0;

    // Pads as GPIOs, inputs enabled, output enable controlled by GPIO_ENABLE.
    for pin in [scl, sda] {
        io_mux.gpio(pin as usize).modify(|_, w| unsafe {
            w.fun_ie().set_bit();
            w.fun_wpu().bit(pullups);
            w.mcu_sel().bits(1);
            w
        });
        gpio.func_out_sel_cfg(pin as usize).write(|w| unsafe {
            w.out_sel().bits(SIMPLE_GPIO_OUT);
            w.oen_sel().set_bit();
            w
        });
    }
    // Open-drain emulation: the latch stays at 0, only the enable toggles.
    gpio.out_w1tc().write(|w| unsafe { w.bits(both) });
    release(both);
    // Let the pull-ups charge the bus capacitance.
    spin(4 * HALF_PERIOD_SPINS);

    if level(sda_bit) {
        return true;
    }

    for _ in 0..MAX_PULSES {
        drive_low(scl_bit);
        half_period();
        release(scl_bit);
        half_period();
        // Clock stretching: wait until SCL is really high.
        let mut guard = STRETCH_SPINS;
        while !level(scl_bit) && guard > 0 {
            guard -= 1;
            black_box(guard);
        }
        if level(sda_bit) {
            break;
        }
    }

    // STOP: SDA rises while SCL is high.
    drive_low(scl_bit);
    half_period();
    drive_low(sda_bit);
    half_period();
    release(scl_bit);
    half_period();
    release(sda_bit);
    half_period();

    level(sda_bit)
}

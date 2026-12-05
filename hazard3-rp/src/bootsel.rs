//! Boot Select button
//!
//! The RP2350 ROM supports a BOOTSEL button that is used to enter the USB bootloader
//! if held during reset. To avoid wasting GPIO pins, the button is multiplexed onto
//! the CS pin of the QSPI flash, but that makes it somewhat expensive and complicated
//! to utilize outside of the rom's bootloader.
//!
//! This module provides functionality to poll BOOTSEL from an embassy application.

use core::mem;

use hazard3_rp_pac::IO_QSPI;
use hazard3_rp_pac::io::regs::{GpioCtrl, GpioStatus};
use hazard3_rp_pac::io::vals::Oeover;

use crate::Peri;
use crate::flash::in_ram;

/// Reads the BOOTSEL button. Returns true if the button is pressed.
///
/// Reading isn't cheap, as this function waits for core 1 to finish it's current
/// task and for any DMAs from flash to complete
pub fn is_bootsel_pressed(_p: Peri<'_, crate::peripherals::BOOTSEL>) -> bool {
    unsafe {
        // Compute the base address for the GPIO_QSPI_SS_STATUS/GPIO_QSPI_SS_CTRL registers.
        let cs_gpio = IO_QSPI.gpio(3).as_ptr();

        let mut cs_ctrl = GpioCtrl::default();
        cs_ctrl.set_oeover(Oeover::Disable);
        let cs_ctrl: u32 = mem::transmute(cs_ctrl);

        let mut cs_status = 0;
        in_ram(|| cs_status = ram_helpers::read_cs_status(cs_gpio, cs_ctrl)).expect("Must be called from Core 0");

        // bootsel is active low, so invert
        !mem::transmute::<u32, GpioStatus>(cs_status).infrompad()
    }
}

mod ram_helpers {
    /// Temporally reconfigures the CS gpio and returns the GpioStatus.
    /// This function runs from RAM so it can disable flash XIP.
    ///
    /// # Safety
    ///
    /// The caller must ensure flash is idle and will remain idle.
    /// This function must live in ram.
    #[inline(never)]
    #[unsafe(link_section = ".data.ram_func")]
    #[allow(unused_variables)]
    pub unsafe fn read_cs_status(cs_gpio: *mut (), cs_ctrl: u32) -> u32 {
        unimplemented!()
    }
}

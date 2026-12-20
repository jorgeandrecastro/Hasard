//! PFIC interrupt helpers for CH32V203.
//!
//! Inspired by the BL61x CLIC module: centralizes interrupt controller
//! setup so peripheral drivers don't poke PFIC registers directly.

use core::sync::atomic::{AtomicBool, Ordering};

use crate::pac::PFIC;

static INITIALIZED: AtomicBool = AtomicBool::new(false);

/// Initialize PFIC interrupt handling and enable machine external interrupts.
///
/// Idempotent. Safe to call before using IRQ-driven peripherals.
pub fn init() {
    if INITIALIZED.swap(true, Ordering::SeqCst) {
        return;
    }
    // Default threshold: allow all priorities.
    PFIC.ithresdr().write(|v| v.set_threshold(0));
    unsafe {
        riscv::register::mie::set_mext();
        riscv::register::mstatus::set_mie();
    }
}

/// Enable a PFIC interrupt line by IRQ number.
pub fn enable(irq: u16) {
    init();
    let bit = 1u32 << (irq % 32);
    match irq / 32 {
        0 => PFIC.ienr1().write(|v| v.0 = bit),
        1 => PFIC.ienr2().write(|v| v.0 = bit),
        2 => PFIC.ienr3().write(|v| v.0 = bit),
        _ => PFIC.ienr4().write(|v| v.0 = bit),
    }
}

/// Disable a PFIC interrupt line by IRQ number.
pub fn disable(irq: u16) {
    let bit = 1u32 << (irq % 32);
    match irq / 32 {
        0 => PFIC.irer1().write(|v| v.0 = bit),
        1 => PFIC.irer2().write(|v| v.0 = bit),
        2 => PFIC.irer3().write(|v| v.0 = bit),
        _ => PFIC.irer4().write(|v| v.0 = bit),
    }
}

/// Core interrupt dispatch for riscv-rt when `rt` is enabled.
///
/// CH32V203 PFIC delivers external IRQs with `mcause` code equal to the
/// IRQ number (e.g. 47 for `I2C1_EV`). We dispatch through ch32-metapac's
/// `__EXTERNAL_INTERRUPTS` table. Core interrupts fall back to DefaultHandler.
#[cfg(feature = "rt")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _dispatch_core_interrupt(code: usize) {
    unsafe extern "C" {
        fn DefaultHandler();
        static __EXTERNAL_INTERRUPTS: [Vector; 68];
    }
    #[repr(C)]
    #[derive(Copy, Clone)]
    union Vector {
        _handler: unsafe extern "C" fn(),
        _reserved: u32,
    }

    if code >= 16 {
        let idx = code - 16;
        let table = unsafe { &__EXTERNAL_INTERRUPTS };
        if idx < table.len() {
            let handler = unsafe { table[idx]._handler };
            unsafe { handler() };
            return;
        }
    }
    unsafe { DefaultHandler() };
}

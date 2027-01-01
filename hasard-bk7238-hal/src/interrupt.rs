//! Minimal IRQ support for the BK7238 classic ICU (ARM core side).
//!
//! The BK7238 routes IRQ/FIQ sources through the ICU at `0x0080_2000`.
//! This module provides a small line-based dispatcher used by the
//! `rt` IRQ trampoline. It is intentionally minimal:
//!
//! - IRQ lines 0..=15 only (FIQ left masked / unused);
//! - one handler per line, registered before enabling the line;
//! - handlers run in IRQ mode on the IRQ stack; they must clear their
//!   peripheral source and return quickly;
//! - no atomics: registration and enable/disable mask IRQ around table
//!   updates, so this fits the ARMv5TE core without hardware atomics.
//!
//! Boot path: the stock bootloader owns the CPU's low exception vectors
//! at `0x0` (the image vector table at `0x0001_0000` is only used for the
//! reset jump). Its IRQ stub pushes `r0`/`r1` and branches through the
//! handler pointer at `0x0040_0000`; the reset handler installs the HAL
//! trampoline there (and traps in the other five slots), matching the SDK
//! `intc_init` convention.

use core::cell::UnsafeCell;
use core::sync::atomic::{compiler_fence, Ordering};

use crate::pac;

pub const IRQ_LINES: usize = 16;
pub const IRQ_MASK: u32 = 0xFFFF;

pub type Handler = fn();

struct HandlerTable(UnsafeCell<[Option<Handler>; IRQ_LINES]>);

// SAFETY: access is serialized by CPSR I masking (single-core).
unsafe impl Sync for HandlerTable {}

static HANDLERS: HandlerTable = HandlerTable(UnsafeCell::new([None; IRQ_LINES]));

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidLine,
}

extern "C" {
    fn hasard_bk7238_irq_disable() -> u32;
    fn hasard_bk7238_irq_restore(state: u32);
    fn hasard_bk7238_irq_enable();
}

pub fn register(line: usize, handler: Handler) -> Result<(), Error> {
    if line >= IRQ_LINES {
        return Err(Error::InvalidLine);
    }
    let state = unsafe { hasard_bk7238_irq_disable() };
    unsafe {
        (*HANDLERS.0.get())[line] = Some(handler);
    }
    compiler_fence(Ordering::SeqCst);
    unsafe { hasard_bk7238_irq_restore(state) };
    Ok(())
}

pub fn unregister(line: usize) -> Result<(), Error> {
    if line >= IRQ_LINES {
        return Err(Error::InvalidLine);
    }
    let state = unsafe { hasard_bk7238_irq_disable() };
    unsafe {
        (*HANDLERS.0.get())[line] = None;
    }
    compiler_fence(Ordering::SeqCst);
    unsafe { hasard_bk7238_irq_restore(state) };
    Ok(())
}

pub fn enable_line(icu: &pac::Icu, line: usize) -> Result<(), Error> {
    if line >= IRQ_LINES {
        return Err(Error::InvalidLine);
    }
    let bit = 1u32 << line;
    icu.interrupt_enable().modify(|r, w| unsafe { w.bits(r.bits() | bit) });
    icu.global_int_en().modify(|_, w| w.gintr_irq_en().set_bit());
    Ok(())
}

pub fn disable_line(icu: &pac::Icu, line: usize) -> Result<(), Error> {
    if line >= IRQ_LINES {
        return Err(Error::InvalidLine);
    }
    let bit = 1u32 << line;
    icu.interrupt_enable().modify(|r, w| unsafe { w.bits(r.bits() & !bit) });
    Ok(())
}

pub fn pending(icu: &pac::Icu) -> u32 {
    icu.int_status().read().bits() & IRQ_MASK
}

pub fn raw_pending(icu: &pac::Icu) -> u32 {
    icu.int_raw_status().read().bits() & IRQ_MASK
}

pub fn clear_pending(icu: &pac::Icu, line: usize) -> Result<(), Error> {
    if line >= IRQ_LINES {
        return Err(Error::InvalidLine);
    }
    icu.int_status().write(|w| unsafe { w.bits(1u32 << line) });
    Ok(())
}

pub fn unmask_irq() {
    unsafe { hasard_bk7238_irq_enable() };
}

pub fn mask_irq() {
    unsafe {
        hasard_bk7238_irq_disable();
    }
}

/// Disable IRQs and return the previous CPSR state for [`restore_irq_state`].
pub fn save_irq_state() -> u32 {
    unsafe { hasard_bk7238_irq_disable() }
}

/// Restore the CPSR state returned by [`save_irq_state`].
pub fn restore_irq_state(state: u32) {
    unsafe { hasard_bk7238_irq_restore(state) };
}

#[no_mangle]
pub extern "C" fn hasard_bk7238_irq_dispatch() {
    let icu = unsafe { pac::Icu::steal() };
    let mut status = icu.int_status().read().bits() & IRQ_MASK;
    while status != 0 {
        let line = status.trailing_zeros() as usize;
        let bit = 1u32 << line;
        status &= !bit;
        let handler = unsafe { (*HANDLERS.0.get())[line] };
        if let Some(handler) = handler {
            handler();
        } else {
            // Unhandled line: disable it to avoid an interrupt storm.
            icu.interrupt_enable().modify(|r, w| unsafe { w.bits(r.bits() & !bit) });
        }
        icu.int_status().write(|w| unsafe { w.bits(bit) });
    }
}

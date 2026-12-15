//! CLIC interrupt support for the BL616, used by the interrupt-driven
//! `I2C0` driver behind the `i2c-irq` feature.
//!
//! The PAC already provides the `ExternalInterrupt` enum and the
//! `PROVIDE(...)` table in `device.x`, but `riscv-rt` does not dispatch
//! CLIC interrupts through it: it never programs the CLIC in its setup.
//! This module fills that gap, following the Bouffalo SDK startup
//! (`drivers/soc/bl616/std/startup/start.S` and `system_bl616.c`):
//!
//! - [`_setup_interrupts`] points `mtvec` at the `riscv-rt` trap entry
//!   with mode bits `3` (CLIC), keeping the crate's assembly trap frame;
//! - [`init`] programs `CLICCFG`/`MINTTHRESH`, clears every line, and
//!   enables the `I2C0` line (CLIC line 48) in non-vector mode;
//! - [`_dispatch_core_interrupt`] claims CLIC interrupts through the
//!   `mnxti` CSR (0x345) and forwards line 48 to the I2C driver.
//!
//! Enabling `i2c-irq` turns on `riscv-rt/custom-interrupts` and
//! `riscv-rt/custom-setup-interrupts`, so the symbols defined here are
//! the ones linked into the application. Applications must not define
//! their own `_setup_interrupts` or `_dispatch_core_interrupt` when this
//! feature is enabled.
//!
//! Only machine-external interrupts (core code 11) are dispatched.
//! Software/timer core interrupts have no handlers in this runtime yet;
//! unknown CLIC lines are claimed and completed without action so they
//! cannot wedge the controller. [`init`] enables the core external
//! interrupt and global machine interrupts.

use core::sync::atomic::{AtomicBool, Ordering};

/// Base address of the BL616 CLIC.
const CLIC_BASE: usize = 0xE080_0000;
/// `CLICCFG` register offset.
const CLICCFG: usize = CLIC_BASE;
/// `CLICINFO` register offset.
const CLICINFO: usize = CLIC_BASE + 0x4;
/// `MINTTHRESH` register offset.
const MINTTHRESH: usize = CLIC_BASE + 0x8;
/// Offset of `CLICINT[0]`; each line control block is 16 bytes:
/// `IP` at +0, `IE` at +4, `ATTR` at +8, `CTL` at +12.
const CLICINT_BASE: usize = CLIC_BASE + 0x1000;

const CLICINT_IP: usize = 0;
const CLICINT_IE: usize = 4;
const CLICINT_ATTR: usize = 8;
const CLICINT_CTL: usize = 12;

/// CLIC line of `I2C0` (`pac::ExternalInterrupt::I2C0`).
pub(crate) const I2C0_LINE: usize = 48;

/// Number of CLIC lines programmed by [`init`] (lines 0..80).
const CLIC_LINES: usize = 80;

static INITIALIZED: AtomicBool = AtomicBool::new(false);

unsafe fn read32(addr: usize) -> u32 {
    unsafe { core::ptr::read_volatile(addr as *const u32) }
}

unsafe fn write32(addr: usize, value: u32) {
    unsafe { core::ptr::write_volatile(addr as *mut u32, value) }
}

unsafe fn write8(addr: usize, value: u8) {
    unsafe { core::ptr::write_volatile(addr as *mut u8, value) }
}

unsafe fn clicint(line: usize, offset: usize) -> usize {
    CLICINT_BASE + line * 16 + offset
}

unsafe fn read_mnxti() -> usize {
    let value: usize;
    unsafe {
        core::arch::asm!("csrr {0}, 0x345", out(reg) value, options(nomem, nostack));
    }
    value
}

/// Completes the claimed CLIC interrupt by writing 0 to `mnxti` and
/// returns the next claimed interrupt ID (0 if none). This is the CLIC
/// tail-chaining return value; callers must not assume it if hardware
/// behaves differently, see `_dispatch_core_interrupt`.
unsafe fn complete_mnxti() -> usize {
    let mut value = 0usize;
    unsafe {
        core::arch::asm!(
            "csrrw {0}, 0x345, {0}",
            inout(reg) value,
            options(nomem, nostack)
        );
    }
    value
}

unsafe fn set_core_external_interrupt() {
    unsafe {
        // `mie.MEIE` (bit 11) and `mstatus.MIE` (bit 3).
        core::arch::asm!("csrs mie, {0}", in(reg) 1usize << 11, options(nostack, nomem));
        core::arch::asm!("csrs mstatus, {0}", in(reg) 1usize << 3, options(nostack, nomem));
    }
}

/// Initialises the CLIC for interrupt-driven peripherals.
///
/// Programs all control fields from `CLICINFO`, threshold 0, every line
/// disabled/non-vector, then enables the `I2C0` line and the core
/// external interrupt. Idempotent: only the first call programs the
/// controller. Called automatically by `I2c0::new` when the `i2c-irq`
/// feature is enabled; applications may also call it explicitly before
/// starting an executor.
pub fn init() {
    if INITIALIZED.swap(true, Ordering::SeqCst) {
        return;
    }
    unsafe {
        let ctlbits = (read32(CLICINFO) >> 21) & 0xf;
        // `CLICCFG.NLBIT` = ctlbits, `NVBIT` = 0 (SDK `system_bl616.c`).
        write32(CLICCFG, ctlbits << 1);
        write32(MINTTHRESH, 0);

        for line in 0..CLIC_LINES {
            write8(clicint(line, CLICINT_IE), 0);
            write8(clicint(line, CLICINT_IP), 0);
            write8(clicint(line, CLICINT_ATTR), 0);
            write8(clicint(line, CLICINT_CTL), 0);
        }

        let shift = 8u32.saturating_sub(ctlbits);
        let ctl = if shift >= 8 { 1 } else { 1u8 << shift };
        write8(clicint(I2C0_LINE, CLICINT_IP), 0);
        write8(clicint(I2C0_LINE, CLICINT_ATTR), 0);
        write8(clicint(I2C0_LINE, CLICINT_CTL), ctl);
        write8(clicint(I2C0_LINE, CLICINT_IE), 1);

        set_core_external_interrupt();
    }
}

/// `riscv-rt` interrupt setup override: keep the crate trap entry, but
/// select CLIC mode (`mtvec` mode bits 3) like the SDK `start.S`.
#[unsafe(no_mangle)]
pub extern "C" fn _setup_interrupts(_hart_id: usize) {
    unsafe extern "C" {
        fn _start_trap();
    }
    let base = _start_trap as *const () as usize & !0x3;
    unsafe {
        core::arch::asm!("csrw mtvec, {0}", in(reg) base | 3, options(nostack, nomem));
    }
}

/// `riscv-rt` core-interrupt dispatch override.
///
/// For machine-external interrupts, claims pending CLIC lines through
/// `mnxti`, forwards `I2C0` to the I2C driver, completes each line, and
/// follows the completion return value for tail-chained lines. If the
/// completion value repeats the handled ID (unexpected hardware
/// semantics), dispatch stops and lets hardware re-trap if still
/// pending instead of spinning.
#[unsafe(no_mangle)]
pub extern "C" fn _dispatch_core_interrupt(code: usize) {
    // 11 = machine external interrupt. Software/timer core interrupts
    // have no handlers in this runtime yet.
    if code != 11 {
        return;
    }
    let mut id = unsafe { read_mnxti() };
    while id != 0 {
        if id == I2C0_LINE {
            crate::i2c::handle_irq();
        }
        let next = unsafe { complete_mnxti() };
        if next == id {
            break;
        }
        id = next;
    }
}

//! CLIC interrupt support for the BL616, behind the `i2c-irq` feature
//! (currently used by the interrupt-driven `I2C0` driver, and by the
//! template time driver's `schedule_wake` on `TIMER0_CH0`).
//!
//! The PAC already provides the `ExternalInterrupt` enum and the
//! `PROVIDE(...)` table in `device.x`, but `riscv-rt` does not dispatch
//! CLIC interrupts through it: it never programs the CLIC in its setup.
//! This module fills that gap, following the Bouffalo SDK startup
//! (`drivers/soc/bl616/std/startup/start.S` and `system_bl616.c`):
//!
//! - the default `riscv-rt` trap setup is kept (`mtvec` direct mode):
//!   the CLIC asserts the standard machine-external interrupt and the
//!   crate trap frame does the saving/restoring;
//! - [`init`] programs `CLICCFG`/`MINTTHRESH` and clears every line;
//! - [`bind`] registers a handler for a line (level/priority, non-vector
//!   mode) in a small static table;
//! - [`_dispatch_core_interrupt`] claims CLIC interrupts through the
//!   `mnxti` CSR (0x345) and calls the handler registered for each line.
//!
//! Enabling `i2c-irq` turns on `riscv-rt/custom-interrupts`, so the
//! dispatch symbol defined here is the one linked into the application.
//! Applications must not define their own `_dispatch_core_interrupt`
//! when this feature is enabled.
//!
//! Only machine-external interrupts (core code 11) are dispatched.
//! Software/timer core interrupts have no handlers in this runtime yet;
//! unknown CLIC lines are claimed and completed without action so they
//! cannot wedge the controller. [`init`] enables the core external
//! interrupt and global machine interrupts.

use core::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};

pub use crate::pac::interrupt::ExternalInterrupt;

/// Base address of the BL616 CLIC.
const CLIC_BASE: usize = 0xE080_0000;
/// `CLICCFG` register offset.
const CLICCFG: usize = CLIC_BASE;
/// `CLICINFO` register offset.
const CLICINFO: usize = CLIC_BASE + 0x4;
/// `MINTTHRESH` register offset.
const MINTTHRESH: usize = CLIC_BASE + 0x8;
/// Offset of `CLICINT[0]`; each line control block is 4 bytes:
/// `IP` at +0, `IE` at +1, `ATTR` at +2, `CTL` at +3
/// (SDK `core_rv32.h` `CLIC_INT_Control` struct).
const CLICINT_BASE: usize = CLIC_BASE + 0x1000;

const CLICINT_IP: usize = 0;
const CLICINT_IE: usize = 1;
const CLICINT_ATTR: usize = 2;
const CLICINT_CTL: usize = 3;

/// Number of CLIC lines programmed by [`init`] (lines 0..80).
const CLIC_LINES: usize = 80;

static INITIALIZED: AtomicBool = AtomicBool::new(false);
/// `CLICINTCTLBITS` captured by [`init`] (level bits in `CLICINT[i].CTL`).
static NLBITS: AtomicU8 = AtomicU8::new(0);
/// Handler table indexed by CLIC line; 0 means unbound. Stores function
/// addresses as `usize` (cast via `*const ()` to avoid integer casts of
/// function items).
static HANDLERS: [AtomicUsize; CLIC_LINES] = [const { AtomicUsize::new(0) }; CLIC_LINES];

/// Interrupt handler signature registered with [`bind`].
pub type Handler = extern "C" fn();

/// CLIC interrupt level (priority). Higher levels preempt lower ones
/// once above the [`init`] threshold of 0. Values are encoded into the
/// top `nlbits` bits of `CLICINT[i].CTL`; use [`Priority::DEFAULT`] for a
/// normal peripheral interrupt.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Priority(u8);

impl Priority {
    /// Creates a priority from a raw level (0 is stored as 1, the
    /// minimum interruptible level).
    pub const fn from_level(level: u8) -> Self {
        Self(if level == 0 { 1 } else { level })
    }

    /// Default peripheral priority (level 1).
    pub const DEFAULT: Self = Self(1);

    fn encode(self) -> u8 {
        let nlbits = u32::from(NLBITS.load(Ordering::SeqCst));
        let shift = 8u32.saturating_sub(nlbits);
        if shift >= 8 {
            self.0.max(1)
        } else {
            self.0.max(1) << shift
        }
    }
}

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
    CLICINT_BASE + line * 4 + offset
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
/// disabled/non-vector, and the core external interrupt. Idempotent:
/// only the first call programs the controller. Called automatically by
/// [`bind`] and by `I2c0::new` when the `i2c-irq` feature is enabled;
/// applications may also call it explicitly before starting an executor.
pub fn init() {
    if INITIALIZED.swap(true, Ordering::SeqCst) {
        return;
    }
    unsafe {
        let ctlbits = (read32(CLICINFO) >> 21) & 0xf;
        NLBITS.store(ctlbits as u8, Ordering::SeqCst);
        // `CLICCFG.NLBIT` = ctlbits, `NVBIT` = 0 (SDK `system_bl616.c`).
        write32(CLICCFG, ctlbits << 1);
        write32(MINTTHRESH, 0);

        for line in 0..CLIC_LINES {
            write8(clicint(line, CLICINT_IE), 0);
            write8(clicint(line, CLICINT_IP), 0);
            write8(clicint(line, CLICINT_ATTR), 0);
            write8(clicint(line, CLICINT_CTL), 0);
        }

        set_core_external_interrupt();
    }
}

/// Binds `handler` to a CLIC line at `priority` (non-vector mode) and
/// enables the line. The peripheral-level interrupt sources stay masked
/// until the driver arms them itself, mirroring the ESP32-C3 HAL split
/// between binding and arming. Rebinding replaces the previous handler.
pub fn bind(interrupt: ExternalInterrupt, handler: Handler, priority: Priority) {
    init();
    let line = interrupt as usize;
    unsafe {
        write8(clicint(line, CLICINT_IP), 0);
        write8(clicint(line, CLICINT_ATTR), 0);
        write8(clicint(line, CLICINT_CTL), priority.encode());
    }
    HANDLERS[line].store(handler as *const () as usize, Ordering::SeqCst);
    unsafe {
        write8(clicint(line, CLICINT_IE), 1);
    }
}

/// Software-pends a CLIC line by setting its `IP` bit. Useful for
/// softirq-style wakeups and for testing trap delivery in isolation.
pub fn pend(interrupt: ExternalInterrupt) {
    let line = interrupt as usize;
    unsafe {
        write8(clicint(line, CLICINT_IP), 1);
    }
}

/// Unbinds a CLIC line: disables it in the CLIC and drops its handler.
pub fn unbind(interrupt: ExternalInterrupt) {
    let line = interrupt as usize;
    HANDLERS[line].store(0, Ordering::SeqCst);
    unsafe {
        write8(clicint(line, CLICINT_IE), 0);
    }
}

fn dispatch_line(id: usize) {
    if id >= CLIC_LINES {
        return;
    }
    let addr = HANDLERS[id].load(Ordering::SeqCst);
    if addr != 0 {
        let handler: Handler =
            unsafe { core::mem::transmute::<*const (), Handler>(addr as *const ()) };
        handler();
    }
}

/// `riscv-rt` core-interrupt dispatch override.
///
/// The CLIC interrupt is claimed through `mnxti` regardless of how it
/// was delivered: in CLIC mode `mcause` already carries the line ID
/// (low 10 bits, as the SDK's `interrupt_entry` masks), but the line
/// is only properly claimed/completed through `mnxti` — reading it
/// claims the highest-priority pending line, writing 0 completes it
/// (and returns the next claimed line for tail-chaining). The direct
/// ID from `mcause` is kept as a fallback for the case where the
/// claim read returns 0. Other core interrupts (software/timer) have
/// no handlers in this runtime yet.
#[unsafe(no_mangle)]
pub extern "C" fn _dispatch_core_interrupt(code: usize) {
    // CLIC delivers the line ID in the low 10 bits of `mcause` (the SDK
    // masks with 0x3FF); level bits may sit above them.
    let code = code & 0x3FF;
    if code == 7 {
        // Machine timer interrupt: used by the time driver's
        // `schedule_wake` (standard RISC-V trap path, no CLIC line).
        #[cfg(feature = "time-driver")]
        crate::time_driver::mtimer_wake();
        return;
    }
    if code == 11 || (16..CLIC_LINES).contains(&code) {
        let mut id = unsafe { read_mnxti() } & 0x3FF;
        if id == 0 && code >= 16 {
            dispatch_line(code);
            let _ = unsafe { complete_mnxti() };
            return;
        }
        while id != 0 {
            dispatch_line(id);
            let next = unsafe { complete_mnxti() } & 0x3FF;
            if next == id {
                break;
            }
            id = next;
        }
    }
}

//! CLIC interrupt support for the BL616, behind the internal `_clic`
//! feature (enabled by `i2c-irq` and `time-driver`).
//!
//! The PAC provides the `ExternalInterrupt` enum and the
//! `PROVIDE(...)` table in `device.x`, but `riscv-rt` does not dispatch
//! CLIC interrupts through it. This module fills that gap, following the
//! Bouffalo SDK startup (`start.S`, `system_bl616.c`, `interrupt.c`):
//!
//! - [`init`] programs `CLICCFG`/`MINTTHRESH`, clears every line, and
//!   configures the core like the SDK: `mie.MEIE`, `mstatus.MIE`,
//!   `MXSTATUS` (THEADISAEE/MM), `MEXSTATUS` (no push/pop), `mstatus.FS`
//!   (Initial), `mtvec` in CLIC mode (3) pointing at our own trap entry,
//!   and `MTVT` at a vector table whose entries all jump to that entry;
//! - the trap entry (`_hasard_trap_entry`, 64-byte aligned global asm)
//!   saves the caller-saved registers, reads `mcause` and calls
//!   [`clic_trap_dispatch`];
//! - [`bind`] registers a handler for a line (priority, non-vector mode)
//!   in a small static table; handlers must deassert their source;
//! - [`_dispatch_core_interrupt`]/[`_dispatch_exception`] remain as the
//!   `riscv-rt` overrides for builds that keep riscv-rt's `mtvec`.
//!
//! Only machine interrupts are dispatched. Core codes < 16 that are not
//! CLIC lines have no handlers in this runtime.

use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, AtomicUsize, Ordering};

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

unsafe fn read8(addr: usize) -> u8 {
    unsafe { core::ptr::read_volatile(addr as *const u8) }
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

core::arch::global_asm!(
    r#"
    .section .text.hasard_trap_entry, "ax"
    .balign 64
    .global _hasard_trap_entry
_hasard_trap_entry:
    addi sp, sp, -64
    sw ra, 0(sp)
    sw t0, 4(sp)
    sw t1, 8(sp)
    sw t2, 12(sp)
    sw a0, 16(sp)
    sw a1, 20(sp)
    sw a2, 24(sp)
    sw a3, 28(sp)
    sw a4, 32(sp)
    sw a5, 36(sp)
    sw a6, 40(sp)
    sw a7, 44(sp)
    sw t3, 48(sp)
    sw t4, 52(sp)
    sw t5, 56(sp)
    sw t6, 60(sp)
    csrr a0, mcause
    call clic_trap_dispatch
    lw ra, 0(sp)
    lw t0, 4(sp)
    lw t1, 8(sp)
    lw t2, 12(sp)
    lw a0, 16(sp)
    lw a1, 20(sp)
    lw a2, 24(sp)
    lw a3, 28(sp)
    lw a4, 32(sp)
    lw a5, 36(sp)
    lw a6, 40(sp)
    lw a7, 44(sp)
    lw t3, 48(sp)
    lw t4, 52(sp)
    lw t5, 56(sp)
    lw t6, 60(sp)
    addi sp, sp, 64
    mret
    "#
);

unsafe extern "C" {
    fn _hasard_trap_entry();
}

core::arch::global_asm!(
    r#"
    .section .text.hasard_mtvt, "ax"
    .balign 64
    .global _hasard_vector_table
_hasard_vector_table:
    .option push
    .option norvc
    .rept 80
    jal zero, _hasard_trap_entry
    .endr
    .option pop
    "#
);

unsafe extern "C" {
    fn _hasard_vector_table();
}

/// Rust side of [`_hasard_trap_entry`]: dispatches by `mcause` code.
#[unsafe(no_mangle)]
extern "C" fn clic_trap_dispatch(cause: usize) {
    let code = cause & 0x3FF;
    if code == 11 {
        // Generic machine-external without a line id: first pending
        // enabled line.
        for line in 0..CLIC_LINES {
            let ip = unsafe { read8(clicint(line, CLICINT_IP)) };
            let ie = unsafe { read8(clicint(line, CLICINT_IE)) };
            if ip & 1 != 0 && ie & 1 != 0 {
                dispatch_line(line);
                break;
            }
        }
    } else if code < CLIC_LINES {
        dispatch_line(code);
    }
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

        // T-Head core extensions, as the SDK does at startup
        // (`system_bl616.c`): enable THEADISAEE (MXSTATUS bit 22) and MM
        // (bit 15) so T-Head CSRs/instructions (e.g. `mnxti`) are legal,
        // and clear MEXSTATUS SPUSHEN/SPSWAPEN (bits 16-17) so the core
        // does not use push/pop interrupt stacking.
        let mut mxstatus: usize;
        core::arch::asm!("csrr {0}, 0x7c0", out(reg) mxstatus, options(nomem, nostack));
        mxstatus |= (1 << 22) | (1 << 15);
        core::arch::asm!("csrw 0x7c0, {0}", in(reg) mxstatus, options(nomem, nostack));
        let mut mexstatus: usize;
        core::arch::asm!("csrr {0}, 0x7e1", out(reg) mexstatus, options(nomem, nostack));
        mexstatus &= !(0x3 << 16);
        core::arch::asm!("csrw 0x7e1, {0}", in(reg) mexstatus, options(nomem, nostack));

        // Point mtvec at our own trap entry in CLIC mode (MODE = 3, as
        // the SDK does): this bypasses riscv-rt's trap entry entirely.
        let entry = _hasard_trap_entry as *const () as usize;
        core::arch::asm!("csrw mtvec, {0}", in(reg) entry | 0x3, options(nostack, nomem));
        // MTVT: vector table consulted by the CLIC in CLIC mode; every
        // entry jumps to our trap entry (vectorization is transparent).
        let vectors = _hasard_vector_table as *const () as usize;
        core::arch::asm!("csrw 0x307, {0}", in(reg) vectors, options(nostack, nomem));

        // mstatus.FS = Initial (as the SDK does in `start.S`): with FS
        // Off, any floating-point instruction in a trap handler raises an
        // illegal-instruction exception, which nests traps until the
        // stack dies (the trap then never returns).
        let mut mstatus: usize;
        core::arch::asm!("csrr {0}, mstatus", out(reg) mstatus, options(nomem, nostack));
        mstatus &= !(0x3 << 13);
        mstatus |= 1 << 13;
        core::arch::asm!("csrw mstatus, {0}", in(reg) mstatus, options(nomem, nostack));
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

/// Enables or disables a CLIC line without touching its handler or
/// priority (`CLICINT[line].IE`). Used by drivers that want one-shot
/// interrupt arming per operation.
#[cfg(feature = "time-driver")]
pub(crate) fn set_line_enabled(line: usize, enabled: bool) {
    unsafe {
        write8(clicint(line, CLICINT_IE), u8::from(enabled));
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

/// `riscv-rt` core-interrupt dispatch override (kept for builds that keep
/// riscv-rt's `mtvec`; [`init`] normally points `mtvec` at
/// `_hasard_trap_entry` instead).
///
/// Dispatches by the line ID in `mcause` (low 10 bits), like the SDK's
/// `interrupt_entry`. Code 11 (generic machine-external) claims through
/// `mnxti` and falls back to scanning the pending enabled CLIC lines.
/// Direct line codes dispatch their bound handler only: the trap entry
/// already claimed the line, and the handler deasserts the source (a
/// level input mirrors the source into the pending bit, so the handler
/// must clear it; re-trapping otherwise starves the main context).
#[unsafe(no_mangle)]
pub extern "C" fn _dispatch_core_interrupt(code: usize) {
    // CLIC delivers the line ID in the low 10 bits of `mcause` (the SDK
    // masks with 0x3FF); level bits may sit above them.
    let code = code & 0x3FF;
    if code == 11 {
        let mut id = unsafe { read_mnxti() } & 0x3FF;
        if id == 0 {
            // Scan for the pending enabled line, dispatch, complete.
            let mut found = 0usize;
            for line in 0..CLIC_LINES {
                let ip = unsafe { read8(clicint(line, CLICINT_IP)) };
                let ie = unsafe { read8(clicint(line, CLICINT_IE)) };
                if ip & 1 != 0 && ie & 1 != 0 {
                    found = line;
                    break;
                }
            }
            if found != 0 {
                dispatch_line(found);
            }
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
    } else if code < CLIC_LINES {
        // Direct line delivery: the trap entry already claimed the line, so
        // do NOT read `mnxti` first (a read claims the *next* interrupt and
        // the following complete would release that one, leaving the entry
        // claim active forever: the pending bit stays set and `mret`
        // re-delivers it, starving the main context - verified on hardware:
        // IP stayed 1 after masking the source and after writing IP=0).
        // Dispatch the handler only. Lines bound as edge-triggered
        // (see `set_edge_triggered`) have their pending bit cleared by
        // hardware when the trap is taken, so `mret` after the handler
        // returns to the main context; level lines rely on the handler
        // deasserting its source.
        dispatch_line(code);
    }
}

/// `riscv-rt` exception dispatch override (enabled through the
/// `custom-exceptions` feature).
///
/// The BL616 CLIC can deliver a peripheral line as an
/// exception-style cause (bit 31 of `mcause` clear, code = line ID).
/// `riscv-rt` would then call this function instead of
/// [`_dispatch_core_interrupt`], and its default implementation ends in
/// an infinite loop for unknown codes, silently swallowing the
/// interrupt. Route codes >= 16 through the same CLIC claim/dispatch
/// loop as interrupts; real exceptions (codes < 16) are recorded and
/// halt.
#[unsafe(no_mangle)]
pub extern "C" fn _dispatch_exception(_trap_frame: &riscv_rt::TrapFrame, code: usize) {
    let code = code & 0x3FF;
    if code >= 16 {
        // Same rule as `_dispatch_core_interrupt`: no `mnxti` read before
        // the handler (it would claim a different interrupt than the one
        // taken on trap entry); handler first, then one complete.
        dispatch_line(code);
        let _ = unsafe { complete_mnxti() };
        return;
    }
    LAST_EXCEPTION.store(code as u32, Ordering::SeqCst);
    loop {
        core::hint::spin_loop();
    }
}

/// Last real (non-CLIC) exception code trapped, kept for debuggers and
/// [`_dispatch_exception`]'s halt loop.
pub static LAST_EXCEPTION: AtomicU32 = AtomicU32::new(0);

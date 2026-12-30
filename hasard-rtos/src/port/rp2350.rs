//! RP2350 Hazard3 (RV32IMAC) port - WIP.
//!
//! Sources (no invented registers/symbols):
//! - SIO MTIME/MTIMECMP/MTIME_CTRL offsets and 1us tick generator:
//!   `hasard-rp-pac/src/rp235x/sio.rs` (mtime_ctrl/mtime/mtimeh/mtimecmp/mtimecmph),
//!   `hasard-rp/src/clocks/setup.rs` (starts RISC-V tick generator at 1MHz),
//!   `hasard-rp/src/time_driver_mtime.rs` / `hasard-time/src/driver_riscv.rs`.
//! - Trap frame shape follows ESP32-C3 port (RV32, no FPU, mstatus.MPIE/MPP, ecall yield).
//! - Tick source: SIO MTIME at 1MHz (RISC-V tick generator) / 100Hz = 10ms.

use core::arch::{asm, global_asm};
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicU32, Ordering};


pub const STACK_WORDS: usize = 2048; // 8 KiB per task
pub const STACK_CANARY: usize = 0xDEAD_C0DE;
pub const MAX_TASKS: usize = 4;

pub const TICK_HZ: u32 = 100; // 10ms
const MTIME_HZ: u64 = 1_000_000; // RP2350 RISC-V tick generator (1us)
const TICK_DELTA: u64 = MTIME_HZ / (TICK_HZ as u64);

const SIO_BASE: usize = 0xd000_0000;
const MTIME_CTRL: usize = SIO_BASE + 0x1a4;
const MTIME_LO: usize = SIO_BASE + 0x1b0;
const MTIME_HI: usize = SIO_BASE + 0x1b4;
const MTIMECMP_LO: usize = SIO_BASE + 0x1b8;
const MTIMECMP_HI: usize = SIO_BASE + 0x1bc;
const CTRL_EN: u32 = 1 << 0;

static TICKS: AtomicU32 = AtomicU32::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Context { pub sp: usize }
impl Context { pub const fn new() -> Self { Self { sp: 0 } } }

pub struct SyncCell<T>(UnsafeCell<T>);
// SAFETY: single-hart access serialized by interrupt-disable critical section.
unsafe impl<T> Sync for SyncCell<T> {}
impl<T> SyncCell<T> {
    pub const fn new(v: T) -> Self { Self(UnsafeCell::new(v)) }
    pub fn with<R, L>(&self, _lock: &L, f: impl FnOnce(&mut T) -> R) -> R {
        let m = cs_enter();
        // SAFETY: interrupts disabled on this hart; exclusive access.
        let r = unsafe { f(&mut *self.0.get()) };
        cs_exit(m);
        r
    }
}

#[inline(always)] unsafe fn read32(addr: usize) -> u32 { unsafe { core::ptr::read_volatile(addr as *const u32) } }
#[inline(always)] unsafe fn write32(addr: usize, value: u32) { unsafe { core::ptr::write_volatile(addr as *mut u32, value) } }

pub fn ticks() -> u32 { TICKS.load(Ordering::Relaxed) }

fn cs_enter() -> usize {
    let m: usize;
    // SAFETY: clear mstatus.MIE (bit 3).
    unsafe { asm!("csrrci {0}, mstatus, 8", out(reg) m, options(nomem, nostack)); }
    m
}
fn cs_exit(prev: usize) {
    let mie = prev & (1 << 3);
    if mie != 0 {
        // SAFETY: restore previous mstatus.MIE bit.
        unsafe { asm!("csrs mstatus, {0}", in(reg) mie, options(nomem, nostack)); }
    }
}

fn read_mtime() -> u64 {
    loop {
        let hi = unsafe { read32(MTIME_HI) };
        let lo = unsafe { read32(MTIME_LO) };
        if unsafe { read32(MTIME_HI) } == hi {
            return ((hi as u64) << 32) | (lo as u64);
        }
    }
}

fn write_mtimecmp(value: u64) {
    // RISC-V privileged spec: avoid spurious match while writing halves.
    unsafe {
        write32(MTIMECMP_HI, u32::MAX);
        write32(MTIMECMP_LO, value as u32);
        write32(MTIMECMP_HI, (value >> 32) as u32);
    }
}

pub fn make_context(entry: usize, stack: &mut [usize; STACK_WORDS]) -> Context {
    let top = stack.as_ptr() as usize + core::mem::size_of_val(stack);
    let mut sp = top & !0xFusize;
    sp -= 272;
    let gp: usize;
    let tp: usize;
    // SAFETY: read current gp/tp.
    unsafe { asm!("mv {}, gp", out(reg) gp, options(nomem, nostack)); }
    unsafe { asm!("mv {}, tp", out(reg) tp, options(nomem, nostack)); }
    // SAFETY: frame inside static stack.
    unsafe {
        let p = sp as *mut u32;
        core::ptr::write_bytes(p as *mut u8, 0, 272);
        core::ptr::write(p.add(0), entry as u32); // mepc
        // mstatus: MPIE=1 (bit7), MPP=Machine (bits 11-12 = 3)
        let mstatus: u32 = (1 << 7) | (3 << 11);
        core::ptr::write(p.add(1), mstatus);
        core::ptr::write(p.add(3), gp as u32);
        core::ptr::write(p.add(4), tp as u32);
    }
    Context { sp }
}

unsafe extern "C" {
    fn hasard_rtos_trap_entry();
    fn hasard_rtos_start_first(sp: usize) -> !;
}

global_asm!(r#"
.section .text.hasard_rtos_trap, "ax"
.balign 16
.global hasard_rtos_trap_entry
.global hasard_rtos_start_first

hasard_rtos_trap_entry:
    addi sp, sp, -272
    sw ra,   8(sp)
    sw gp,  12(sp)
    sw tp,  16(sp)
    sw t0,  20(sp)
    sw t1,  24(sp)
    sw t2,  28(sp)
    sw s0,  32(sp)
    sw s1,  36(sp)
    sw a0,  40(sp)
    sw a1,  44(sp)
    sw a2,  48(sp)
    sw a3,  52(sp)
    sw a4,  56(sp)
    sw a5,  60(sp)
    sw a6,  64(sp)
    sw a7,  68(sp)
    sw s2,  72(sp)
    sw s3,  76(sp)
    sw s4,  80(sp)
    sw s5,  84(sp)
    sw s6,  88(sp)
    sw s7,  92(sp)
    sw s8,  96(sp)
    sw s9, 100(sp)
    sw s10,104(sp)
    sw s11,108(sp)
    sw t3, 112(sp)
    sw t4, 116(sp)
    sw t5, 120(sp)
    sw t6, 124(sp)

    csrr t0, mepc
    csrr t1, mstatus
    sw t0, 0(sp)
    sw t1, 4(sp)

    mv a0, sp
    csrr a1, mcause
    call hasard_rtos_trap_dispatch
    mv sp, a0

    lw t0, 0(sp)
    lw t1, 4(sp)
    csrw mepc, t0
    csrw mstatus, t1

    lw ra,   8(sp)
    lw gp,  12(sp)
    lw tp,  16(sp)
    lw t0,  20(sp)
    lw t1,  24(sp)
    lw t2,  28(sp)
    lw s0,  32(sp)
    lw s1,  36(sp)
    lw a0,  40(sp)
    lw a1,  44(sp)
    lw a2,  48(sp)
    lw a3,  52(sp)
    lw a4,  56(sp)
    lw a5,  60(sp)
    lw a6,  64(sp)
    lw a7,  68(sp)
    lw s2,  72(sp)
    lw s3,  76(sp)
    lw s4,  80(sp)
    lw s5,  84(sp)
    lw s6,  88(sp)
    lw s7,  92(sp)
    lw s8,  96(sp)
    lw s9, 100(sp)
    lw s10,104(sp)
    lw s11,108(sp)
    lw t3, 112(sp)
    lw t4, 116(sp)
    lw t5, 120(sp)
    lw t6, 124(sp)
    addi sp, sp, 272
    mret

hasard_rtos_start_first:
    mv sp, a0
    lw t0, 0(sp)
    lw t1, 4(sp)
    csrw mepc, t0
    csrw mstatus, t1
    lw ra,   8(sp)
    lw gp,  12(sp)
    lw tp,  16(sp)
    lw t0,  20(sp)
    lw t1,  24(sp)
    lw t2,  28(sp)
    lw s0,  32(sp)
    lw s1,  36(sp)
    lw a0,  40(sp)
    lw a1,  44(sp)
    lw a2,  48(sp)
    lw a3,  52(sp)
    lw a4,  56(sp)
    lw a5,  60(sp)
    lw a6,  64(sp)
    lw a7,  68(sp)
    lw s2,  72(sp)
    lw s3,  76(sp)
    lw s4,  80(sp)
    lw s5,  84(sp)
    lw s6,  88(sp)
    lw s7,  92(sp)
    lw s8,  96(sp)
    lw s9, 100(sp)
    lw s10,104(sp)
    lw s11,108(sp)
    lw t3, 112(sp)
    lw t4, 116(sp)
    lw t5, 120(sp)
    lw t6, 124(sp)
    addi sp, sp, 272
    mret
"#);

#[unsafe(no_mangle)]
pub extern "C" fn hasard_rtos_trap_dispatch(sp: usize, mcause: usize) -> usize {
    let is_irq = (mcause & 0x8000_0000) != 0;
    let code = mcause & 0x7fff_ffff;
    if is_irq {
        if code == 7 {
            // Machine timer interrupt.
            let next = read_mtime().wrapping_add(TICK_DELTA);
            write_mtimecmp(next);
            let now = TICKS.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
            #[cfg(feature = "time")]
            crate::time_driver::on_tick(now as u64);
            return crate::sched::schedule_on_trap(sp, true);
        }
        return sp;
    }
    if code == 11 {
        // M-mode ecall = voluntary yield.
        unsafe {
            let frame = sp as *mut u32;
            let mepc = core::ptr::read(frame.add(0));
            core::ptr::write(frame.add(0), mepc.wrapping_add(4));
        }
        return crate::sched::schedule_on_trap(sp, false);
    }
    loop { core::hint::spin_loop(); }
}

pub fn init_tick() {
    // Ensure MTIME is running (clocks init normally does this; keep safe).
    unsafe {
        let mut ctrl = read32(MTIME_CTRL);
        ctrl |= CTRL_EN;
        write32(MTIME_CTRL, ctrl);
    }
    let next = read_mtime().wrapping_add(TICK_DELTA);
    write_mtimecmp(next);
    // Enable machine timer interrupt (mie.MTIE, bit 7).
    unsafe { asm!("csrs mie, {0}", in(reg) 1usize << 7, options(nostack, nomem)); }
    // mtvec direct mode.
    let entry = hasard_rtos_trap_entry as *const () as usize;
    unsafe { asm!("csrw mtvec, {0}", in(reg) entry, options(nostack, nomem)); }
}

pub fn yield_now() {
    unsafe { asm!("ecall", options(nomem, nostack)); }
}

/// # Safety
/// `sp` must be a valid context frame produced by `make_context` inside a static stack.
pub unsafe fn start_first(sp: usize) -> ! {
    unsafe { hasard_rtos_start_first(sp) }
}

pub fn wfi() { unsafe { core::arch::asm!("wfi", options(nomem, nostack)); } }

pub fn irq_disable() -> usize { cs_enter() }
pub fn irq_restore(prev: usize) { cs_exit(prev) }

pub fn trace_byte(_uart_base: usize, _b: u8) {}
pub fn bind_irq(_line: usize, _handler: unsafe extern "C" fn(), _priority: u8) {}
pub fn enable_irq(_line: usize, _en: bool) {}

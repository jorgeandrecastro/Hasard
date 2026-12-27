//! RISC-V / T-Head E907 port (BL61x, RV32IMAFC, single hart).
//!
//! Sources (no invented registers/symbols):
//! - Stack alignment 16 bytes: RISC-V psABI.
//! - Context switch saves callee-saved s0-s11 + ra; voluntary yield only in 0.0.1
//!   (no preemption, no tick, no FPU save in this step).
//! - UART0 MMIO base 0x2000_A000: `hasard-bl61x-pac/src/memory_map.rs` (`UART0_BASE`).
//! - UART FIFO write data register offset 0x88: `hasard-bl61x-pac/src/uart.rs` (`data_write`, "0x88").
//! - UART FIFO config 1 offset 0x84, transmit_count bits 0:5:
//!   `hasard-bl61x-pac/src/uart.rs` / `hasard-bl61x-pac/src/uart/fifo_config_1.rs`.
//!
//! Not hardware-validated.

use core::arch::{asm, global_asm};
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, Ordering};

pub const STACK_WORDS: usize = 1024; // 4 KiB per task
pub const STACK_CANARY: usize = 0xDEAD_C0DE;
const UART_FIFO_WDATA_OFFSET: usize = 0x88; // PAC uart.rs: data_write at 0x88
const UART_FIFO_CFG1_OFFSET: usize = 0x84; // PAC uart.rs: fifo_config_1 at 0x84

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Context {
    pub sp: usize,
}

impl Context {
    pub const fn new() -> Self {
        Self { sp: 0 }
    }
}

/// Single-hart synchronized cell. Unsafe internals confined to this module.
pub struct SyncCell<T>(UnsafeCell<T>);
// SAFETY: single-hart access serialized by lock() discipline in this module.
unsafe impl<T> Sync for SyncCell<T> {}
impl<T> SyncCell<T> {
    pub const fn new(v: T) -> Self {
        Self(UnsafeCell::new(v))
    }

    pub fn with<R>(&self, lock: &AtomicBool, f: impl FnOnce(&mut T) -> R) -> R {
        while lock
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            core::hint::spin_loop();
        }
        // SAFETY: LOCKED provides mutual exclusion on single hart; no preemption in 0.0.1.
        let r = unsafe { f(&mut *self.0.get()) };
        lock.store(false, Ordering::Release);
        r
    }
}

/// Prepare a stack frame restored by yield restore / start_first.
/// Layout (16 x usize = 64 bytes, 16-byte aligned): ra, s0-s11, pad,pad,pad.
pub fn make_context(entry: usize, stack: &mut [usize; STACK_WORDS]) -> Context {
    let top = stack.as_ptr() as usize + core::mem::size_of_val(stack);
    let mut sp = top & !0xFusize; // 16-byte align (RISC-V psABI)
    sp -= 16 * core::mem::size_of::<usize>();
    let frame = sp as *mut usize;
    // SAFETY: `frame` is inside the provided static stack, 16-byte aligned, and 16 usize slots are written.
    unsafe {
        core::ptr::write(frame.add(0), entry); // ra -> task entry (first ret)
        let mut i = 1;
        while i < 16 {
            core::ptr::write(frame.add(i), 0);
            i += 1;
        }
    }
    Context { sp }
}

// SAFETY: asm implements cooperative context switch for static stacks.
// 0.0.1: voluntary yield only; saves/restores callee-saved ra,s0-s11 (caller-saved
// are clobbered by call). Full context + FPU save required for preemption (step 0.0.2).
global_asm!(
    r#"
.section .text
.global hasard_rtos_yield
.type hasard_rtos_yield, @function

/* Voluntary yield: save callee-saved context, call scheduler, restore next context. */
hasard_rtos_yield:
    addi sp, sp, -64
    sw ra,  0(sp)
    sw s0,  4(sp)
    sw s1,  8(sp)
    sw s2,  12(sp)
    sw s3,  16(sp)
    sw s4,  20(sp)
    sw s5,  24(sp)
    sw s6,  28(sp)
    sw s7,  32(sp)
    sw s8,  36(sp)
    sw s9,  40(sp)
    sw s10, 44(sp)
    sw s11, 48(sp)
    sw zero,52(sp)
    sw zero,56(sp)
    sw zero,60(sp)

    mv a0, sp
    call hasard_rtos_schedule
    mv sp, a0

    lw ra,  0(sp)
    lw s0,  4(sp)
    lw s1,  8(sp)
    lw s2,  12(sp)
    lw s3,  16(sp)
    lw s4,  20(sp)
    lw s5,  24(sp)
    lw s6,  28(sp)
    lw s7,  32(sp)
    lw s8,  36(sp)
    lw s9,  40(sp)
    lw s10, 44(sp)
    lw s11, 48(sp)
    addi sp, sp, 64
    ret
"#
);

unsafe extern "C" {
    fn hasard_rtos_yield();
}

pub fn yield_now() {
    // SAFETY: cooperative context switch between statically allocated task stacks;
    // called from task context with a valid stack frame prepared by make_context/yield asm.
    unsafe {
        hasard_rtos_yield();
    }
}

/// # Safety
/// `sp` must be a valid context frame produced by `make_context` inside a static stack.
pub unsafe fn start_first(sp: usize) -> ! {
    // SAFETY: caller guarantees `sp` points to a prepared context frame in a static task stack.
    // Restores callee-saved frame prepared by make_context and returns into task entry.
    unsafe {
        asm!(
            "mv sp, {sp}",
            "lw ra,  0(sp)",
            "lw s0,  4(sp)",
            "lw s1,  8(sp)",
            "lw s2,  12(sp)",
            "lw s3,  16(sp)",
            "lw s4,  20(sp)",
            "lw s5,  24(sp)",
            "lw s6,  28(sp)",
            "lw s7,  32(sp)",
            "lw s8,  36(sp)",
            "lw s9,  40(sp)",
            "lw s10, 44(sp)",
            "lw s11, 48(sp)",
            "addi sp, sp, 64",
            "ret",
            sp = in(reg) sp,
            options(noreturn)
        );
    }
}

/// Trace one byte to UART data_write (0x88). Polls TX FIFO count (fifo_config_1 @0x84).
/// Assumes UART is already configured by ROM/boot/app (115200 typical on BL616DK).
pub fn trace_byte(uart_base: usize, b: u8) {
    // SAFETY: uart_base is expected to be a valid UART MMIO base (BL616 UART0 0x2000_A000,
    // per hasard-bl61x-pac memory_map.rs). Offsets 0x84/0x88 per PAC uart.rs.
    unsafe {
        let fifo_cfg1 = (uart_base + UART_FIFO_CFG1_OFFSET) as *const u32;
        let mut spins = 0u32;
        // transmit_count bits 0:5 (PAC uart/fifo_config_1.rs). Wait while == 0 (full),
        // same condition as hasard-bl61x-hal/src/uart.rs write().
        while (core::ptr::read_volatile(fifo_cfg1) & 0x3F) == 0 {
            core::hint::spin_loop();
            spins += 1;
            if spins > 200_000 {
                break;
            }
        }
        core::ptr::write_volatile((uart_base + UART_FIFO_WDATA_OFFSET) as *mut u32, b as u32);
    }
}

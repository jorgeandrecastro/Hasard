//! ESP32-C3 port (RV32IMC, single hart) - WIP, not hardware-validated.
//!
//! Sources (no invented registers/symbols):
//! - SYSTIMER target0: `hasard-esp32-c3-hal/src/time_driver.rs` (unit0 tick, comp0 load, target0_work_en,
//!   int_clr/int_ena, Interrupt::SYSTIMER_TARGET0 Priority1 binding).
//! - SYSTIMER MMIO access pattern: `hasard-esp32-c3-hal/src/systimer.rs` (unit0_op update/value_valid).
//! - Trap/stack frame shape follows bl61x port (RV32, 16-byte stack, mstatus.MPIE/MPP, ecall yield).
//! - Tick source: SYSTIMER UNIT0 (16MHz XTAL) / 10_000 = 100Hz (10ms), matching HAL TICKS_PER_SECOND=1_000_000.

use core::arch::{asm, global_asm};
use core::cell::UnsafeCell;
#[cfg(not(feature = "portable-atomic"))]
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};
#[cfg(feature = "portable-atomic")]
use portable_atomic::{AtomicBool, AtomicU32, Ordering};

use esp32c3::SYSTIMER;

pub const STACK_WORDS: usize = 2048; // 8 KiB per task
pub const STACK_CANARY: usize = 0xDEAD_C0DE;

pub const TICK_HZ: u32 = 100; // 10ms
const SYSTIMER_HZ: u32 = 16_000_000; // UNIT0 ticks at 16MHz from XTAL (HAL)
const TICK_DELTA: u64 = (SYSTIMER_HZ / TICK_HZ) as u64; // 160_000

static TICKS: AtomicU32 = AtomicU32::new(0);
static PREEMPT_COUNT: AtomicU32 = AtomicU32::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Context { pub sp: usize }
impl Context { pub const fn new() -> Self { Self { sp: 0 } } }

pub struct SyncCell<T>(UnsafeCell<T>);
// SAFETY: single-hart access serialized by interrupt-disable critical section.
unsafe impl<T> Sync for SyncCell<T> {}
impl<T> SyncCell<T> {
    pub const fn new(v: T) -> Self { Self(UnsafeCell::new(v)) }
    pub fn with<R>(&self, _lock: &AtomicBool, f: impl FnOnce(&mut T) -> R) -> R {
        let m = cs_enter();
        // SAFETY: interrupts disabled on this hart; exclusive access.
        let r = unsafe { f(&mut *self.0.get()) };
        cs_exit(m);
        r
    }
}

pub fn ticks() -> u32 { TICKS.load(Ordering::Relaxed) }
pub fn preempt_count() -> u32 { PREEMPT_COUNT.load(Ordering::Relaxed) }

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

fn systimer() -> SYSTIMER { unsafe { SYSTIMER::steal() } }

fn read_counter() -> u64 {
    let t = systimer();
    t.unit0_op().write(|w| w.update().set_bit());
    while !t.unit0_op().read().value_valid().bit_is_set() {}
    let hi = t.unit0_value().hi().read().bits() as u64;
    let lo = t.unit0_value().lo().read().bits() as u64;
    (hi << 32) | lo
}

fn set_alarm(at: u64) {
    let t = systimer();
    let hi = ((at >> 32) & 0xFFFF_F) as u32;
    let lo = (at & 0xFFFF_FFFF) as u32;
    t.trgt(0).hi().write(|w| unsafe { w.hi().bits(hi) });
    t.trgt(0).lo().write(|w| unsafe { w.lo().bits(lo) });
    t.comp0_load().write(|w| w.load().set_bit());
    t.conf().modify(|_, w| w.target0_work_en().set_bit());
}

/// Frame (272 bytes, 16-byte aligned) - same layout as bl61x port.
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
.balign 4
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
    let code = mcause & 0x3FF;
    if is_irq {
        // SYSTIMER target0 interrupt is routed via interrupt controller; with direct mtvec trap
        // we treat any external/machine interrupt as tick source only when target0 fired.
        let t = systimer();
        let fired = t.int_raw().read().target0().bit_is_set();
        if fired {
            t.int_clr().write(|w| w.target0().clear_bit_by_one());
            let next = read_counter().wrapping_add(TICK_DELTA);
            set_alarm(next);
            let now = TICKS.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
            PREEMPT_COUNT.fetch_add(1, Ordering::Relaxed);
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
    let t = systimer();
    t.conf().modify(|_, w| {
        w.target0_work_en().set_bit();
        w
    });
    t.target0_conf().write(|w| unsafe {
        w.timer_unit_sel().clear_bit();
        w.period_mode().clear_bit();
        w.period().bits(0);
        w
    });
    t.int_clr().write(|w| w.target0().clear_bit_by_one());
    t.int_ena().write(|w| w.target0().set_bit());
    let next = read_counter().wrapping_add(TICK_DELTA);
    set_alarm(next);

    // SAFETY: install direct trap handler and enable machine interrupts.
    unsafe {
        let entry = hasard_rtos_trap_entry as *const () as usize;
        asm!("csrw mtvec, {0}", in(reg) entry, options(nostack, nomem));
        // enable external + machine interrupts (MEIE/MTIE/MSIE bits 11/7/3) conservatively
        asm!("csrs mie, {0}", in(reg) (1usize << 11) | (1usize << 7) | (1usize << 3), options(nomem, nostack));
        // mstatus.MIE will be enabled by start_first frame / mret
    }
}

pub fn yield_now() {
    // SAFETY: ecall triggers M-mode exception code 11 handled by our trap.
    unsafe { asm!("ecall", options(nomem, nostack)); }
}

/// # Safety
/// `sp` must be a valid context frame produced by `make_context` inside a static stack.
pub unsafe fn start_first(sp: usize) -> ! {
    unsafe { hasard_rtos_start_first(sp) }
}

pub fn wfi() {
    unsafe { core::arch::asm!("wfi", options(nomem, nostack)); }
}

pub fn irq_disable() -> usize { cs_enter() }
pub fn irq_restore(prev: usize) { cs_exit(prev) }

// No CLIC on ESP32-C3; stubs keep API surface for code gated elsewhere.
pub fn bind_irq(_line: usize, _handler: unsafe extern "C" fn(), _priority: u8) {}
pub fn enable_irq(_line: usize, _en: bool) {}

pub fn trace_byte(_uart_base: usize, _b: u8) {}

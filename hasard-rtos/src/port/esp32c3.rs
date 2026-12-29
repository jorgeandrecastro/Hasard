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
use portable_atomic::{AtomicU32, Ordering};
#[cfg(feature = "portable-atomic")]
use portable_atomic::{AtomicU32, Ordering};

use hasard_esp32_c3_pac::Systimer as SYSTIMER;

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
    pub fn with<R, L>(&self, _lock: &L, f: impl FnOnce(&mut T) -> R) -> R {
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

fn enable_systimer_clock() {
    let system = unsafe { hasard_esp32_c3_pac::System::steal() };
    system.perip_clk_en0().modify(|_, w| w.systimer_clk_en().set_bit());
    system.perip_rst_en0().modify(|_, w| w.systimer_rst().clear_bit());
}

fn dbg_putc(b: u8) {
    // ESP32-C3 USB Serial/JTAG EP1 (best-effort, non-blocking).
    let conf = 0x6004_3004usize as *const u32;
    let fifo = 0x6004_3000usize as *mut u32;
    unsafe {
        let mut n = 0u32;
        while (core::ptr::read_volatile(conf) & (1 << 1)) == 0 && n < 20_000 { n += 1; }
        if n >= 20_000 { return; }
        core::ptr::write_volatile(fifo, b as u32);
        core::ptr::write_volatile(0x6004_3004usize as *mut u32, 1 << 2);
    }
}

fn read_counter() -> u64 {
    let t = systimer();
    t.unit0_op().write(|w| w.timer_unit0_update().set_bit());
    while !t.unit0_op().read().timer_unit0_value_valid().bit_is_set() {}
    let hi = t.unit0_value_hi().read().timer_unit0_value_hi().bits() as u64;
    let lo = t.unit0_value_lo().read().timer_unit0_value_lo().bits() as u64;
    (hi << 32) | lo
}

fn set_alarm(at: u64) {
    let t = systimer();
    let hi = ((at >> 32) & 0xFFFF_F) as u32;
    let lo = (at & 0xFFFF_FFFF) as u32;
    t.target0_hi().write(|w| unsafe { w.timer_target0_hi().bits(hi) });
    t.target0_lo().write(|w| unsafe { w.timer_target0_lo().bits(lo) });
    t.comp0_load().write(|w| w.timer_comp0_load().set_bit());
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
.balign 256
.global hasard_rtos_trap_entry
.global hasard_rtos_start_first

hasard_rtos_trap_entry:
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common
    j hasard_rtos_trap_common

hasard_rtos_trap_common:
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
        let fired = t.int_raw().read().target0_int_raw().bit_is_set();
        if fired {
            t.int_clr().write(|w| w.target0_int_clr().set_bit());
            let next = read_counter().wrapping_add(TICK_DELTA);
            set_alarm(next);
            let intc = unsafe { hasard_esp32_c3_pac::InterruptCore0::steal() };
            intc.cpu_int_clear().write(|w| unsafe { w.bits(1u32 << CPU_INT) });
            let now = TICKS.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
            PREEMPT_COUNT.fetch_add(1, Ordering::Relaxed);
            #[cfg(feature = "time")]
            crate::time_driver::on_tick(now as u64);
            return crate::sched::schedule_on_trap(sp, true);
        }
        // spurious: clear mapped CPU int line
        let intc = unsafe { hasard_esp32_c3_pac::InterruptCore0::steal() };
        intc.cpu_int_clear().write(|w| unsafe { w.bits(1u32 << CPU_INT) });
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
    // unexpected trap: report mcause/mepc over UART0+USB-JTAG then park
    unsafe {
        let mepc: usize; asm!("csrr {}, mepc", out(reg) mepc, options(nomem, nostack));
        for &b in b"\n[trap] mcause=" { dbg_putc(b); }
        let mut v = mcause;
        for _ in 0..8 { let n = ((v >> 28) & 0xf) as u8; let c = if n < 10 { b'0'+n } else { b'a'+n-10 }; dbg_putc(c); v <<= 4; }
        for &b in b" mepc=" { dbg_putc(b); }
        v = mepc;
        for _ in 0..8 { let n = ((v >> 28) & 0xf) as u8; let c = if n < 10 { b'0'+n } else { b'a'+n-10 }; dbg_putc(c); v <<= 4; }
        for &b in b" sp=" { dbg_putc(b); }
        v = sp;
        for _ in 0..8 { let n = ((v >> 28) & 0xf) as u8; let c = if n < 10 { b'0'+n } else { b'a'+n-10 }; dbg_putc(c); v <<= 4; }
        for &b in b"\n" { dbg_putc(b); }
    }
    loop { core::hint::spin_loop(); }
}

const CPU_INT: usize = 1; // CPU interrupt line used for systimer tick (WIP choice)

pub fn init_tick() {
    enable_systimer_clock();
    let t = systimer();
    t.conf().modify(|_, w| {
        w.timer_unit0_work_en().set_bit();
        w.target0_work_en().set_bit();
        w
    });
    t.target0_conf().write(|w| unsafe {
        w.target0_timer_unit_sel().clear_bit();
        w.target0_period_mode().clear_bit();
        w.target0_period().bits(0);
        w
    });
    t.int_clr().write(|w| w.target0_int_clr().set_bit());
    t.int_ena().write(|w| w.target0_int_ena().set_bit());
    let next = read_counter().wrapping_add(TICK_DELTA);
    set_alarm(next);

    // Route SYSTIMER_TARGET0 peripheral source -> CPU interrupt line, enable it.
    // WIP: ESP32-C3 interrupt matrix (direct mtvec mode owned by RTOS).
    let intc = unsafe { hasard_esp32_c3_pac::InterruptCore0::steal() };
    intc.cpu_int_enable().modify(|r, w| unsafe { w.bits(r.bits() & !(1u32 << CPU_INT)) });
    intc.cpu_int_clear().write(|w| unsafe { w.bits(1u32 << CPU_INT) });
    intc.systimer_target0_int_map().write(|w| unsafe { w.systimer_target0_int_map().bits(CPU_INT as u8) });
    intc.cpu_int_pri_1().write(|w| unsafe { w.cpu_pri_1_map().bits(15) }); // max priority
    intc.cpu_int_type().modify(|r, w| unsafe { w.bits(r.bits() & !(1u32 << CPU_INT)) }); // level
    intc.cpu_int_thresh().write(|w| unsafe { w.cpu_int_thresh().bits(0) });
    intc.cpu_int_enable().modify(|r, w| unsafe { w.bits(r.bits() | (1u32 << CPU_INT)) });

    // SAFETY: install vectored trap handler. ESP32-C3 mtvec mode is vectored (bit0 hardwired on some configs).
    // Table is 256-byte aligned: exceptions go to BASE, interrupts to BASE+4*cause.
    unsafe {
        let base = (hasard_rtos_trap_entry as *const () as usize) & !0xFFusize;
        let entry = base | 1; // vectored
        asm!("csrw mtvec, {0}", in(reg) entry, options(nostack, nomem));
        let back: usize; asm!("csrr {}, mtvec", out(reg) back, options(nomem, nostack));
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




pub fn trace_byte(_uart_base: usize, b: u8) { dbg_putc(b); }

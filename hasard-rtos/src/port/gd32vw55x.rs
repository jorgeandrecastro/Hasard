//! GD32VW55x (Nuclei N307, RV32IMAFC) port - WIP, not hardware-validated.
//!
//! Sources (no invented registers/symbols):
//! - SYSTIMER base 0xD100_0000, MTIMER/MTIMERCMP/MTIMECTL offsets, CLKSRC bit, line 7:
//!   `hasard-gd32vw553-hal/src/time_driver.rs` and `hasard-gd32vw553-pac/src/memory_map.rs`.
//! - ECLIC MMIO base/offsets/layout (`0xD200_0000`, CLICCFG/INFO/MINTTHRESH, INT IP/IE/ATTR/CTL, 4-byte stride):
//!   `hasard-gd32vw553-hal/src/interrupt.rs`.
//! - mtvec CLIC mode (low bits = 3), MTVT CSR 0x307, mstatus.MIE/MEIE, mstatus.FS Initial:
//!   `hasard-gd32vw553-hal/src/interrupt.rs`.
//! - Ecall exception code 11 (M-mode) used for voluntary yield (RISC-V priv spec), same as bl61x port.
//!
//! Tick: SYSTIMER MTIMER at SYSTIMER_HZ (default 16MHz IRC16M, CLKSRC=system clock) / 100Hz = 10ms.

use core::arch::{asm, global_asm};
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicU32, Ordering};

#[cfg(not(feature = "portable-atomic"))]
use core::sync::atomic::AtomicUsize;
#[cfg(feature = "portable-atomic")]
use portable_atomic::AtomicUsize;

pub const STACK_WORDS: usize = 2048; // 8 KiB per task
pub const STACK_CANARY: usize = 0xDEAD_C0DE;

pub const TICK_HZ: u32 = 100; // 10ms
const SYSTIMER_HZ: u64 = 16_000_000; // reset IRC16M, MTIMECTL.CLKSRC=1
const TICK_DELTA: u64 = SYSTIMER_HZ / (TICK_HZ as u64);

// SYSTIMER (NMSIS)
const SYSTIMER_BASE: usize = 0xD100_0000;
const MTIMER: usize = SYSTIMER_BASE;
const MTIMERCMP: usize = SYSTIMER_BASE + 0x8;
const MTIMECTL: usize = SYSTIMER_BASE + 0xFF8;
const MTIMECTL_CLKSRC: u32 = 1 << 2;
const TIMER_LINE: usize = 7;

// ECLIC
const ECLIC_BASE: usize = 0xD200_0000;
const CLICCFG: usize = ECLIC_BASE;
const CLICINFO: usize = ECLIC_BASE + 0x4;
const MINTTHRESH: usize = ECLIC_BASE + 0xB;
const CLICINT_BASE: usize = ECLIC_BASE + 0x1000;
const CLICINT_IP: usize = 0;
const CLICINT_IE: usize = 1;
const CLICINT_ATTR: usize = 2;
const CLICINT_CTL: usize = 3;
const ECLIC_LINES: usize = 116;

static TICKS: AtomicU32 = AtomicU32::new(0);
static PREEMPT_COUNT: AtomicU32 = AtomicU32::new(0);

type IrqHandler = unsafe extern "C" fn();
static HANDLERS: [AtomicUsize; ECLIC_LINES] = [const { AtomicUsize::new(0) }; ECLIC_LINES];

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

#[inline(always)] unsafe fn write8(addr: usize, value: u8) { unsafe { core::ptr::write_volatile(addr as *mut u8, value) } }
#[inline(always)] unsafe fn read8(addr: usize) -> u8 { unsafe { core::ptr::read_volatile(addr as *const u8) } }
#[inline(always)] unsafe fn write32(addr: usize, value: u32) { unsafe { core::ptr::write_volatile(addr as *mut u32, value) } }
#[inline(always)] unsafe fn read32(addr: usize) -> u32 { unsafe { core::ptr::read_volatile(addr as *const u32) } }
#[inline(always)] fn clicint(line: usize, offset: usize) -> usize { CLICINT_BASE + line * 4 + offset }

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

unsafe fn read64(addr: usize) -> u64 {
    loop {
        let hi1 = unsafe { read32(addr + 4) };
        let lo = unsafe { read32(addr) };
        let hi2 = unsafe { read32(addr + 4) };
        if hi1 == hi2 { return ((hi1 as u64) << 32) | (lo as u64); }
    }
}
unsafe fn write_compare(cycles: u64) {
    // CLINT-safe sequence: lo=max, hi, lo.
    unsafe {
        write32(MTIMERCMP, u32::MAX);
        write32(MTIMERCMP + 4, (cycles >> 32) as u32);
        write32(MTIMERCMP, cycles as u32);
    }
}
fn cycles_now() -> u64 { unsafe { read64(MTIMER) } }

pub fn bind_irq(line: usize, handler: IrqHandler, priority: u8) {
    if line >= ECLIC_LINES { return; }
    let nlbits = unsafe { (read32(CLICINFO) >> 21) & 0xf };
    let shift = 8u32.saturating_sub(nlbits);
    let pri: u8 = if shift >= 8 { priority.max(1) } else { priority.max(1) << shift };
    // SAFETY: ECLIC MMIO + handler table.
    unsafe {
        HANDLERS[line].store(handler as *const () as usize, Ordering::SeqCst);
        write8(clicint(line, CLICINT_IP), 0);
        write8(clicint(line, CLICINT_ATTR), 0);
        write8(clicint(line, CLICINT_CTL), pri);
        write8(clicint(line, CLICINT_IE), 1);
    }
}
pub fn enable_irq(line: usize, en: bool) {
    if line >= ECLIC_LINES { return; }
    unsafe { write8(clicint(line, CLICINT_IE), if en { 1 } else { 0 }); }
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
        // mstatus: MPIE=1 (bit7), MPP=Machine (bits 11-12 = 3), FS=Initial (bit13)
        let mstatus: u32 = (1 << 7) | (3 << 11) | (1 << 13);
        core::ptr::write(p.add(1), mstatus);
        core::ptr::write(p.add(3), gp as u32);
        core::ptr::write(p.add(4), tp as u32);
    }
    Context { sp }
}

unsafe extern "C" {
    fn hasard_rtos_trap_entry();
    fn hasard_rtos_vector_table();
    fn hasard_rtos_start_first(sp: usize) -> !;
}

global_asm!(r#"
.section .text.hasard_rtos_trap, "ax"
.balign 64
.global hasard_rtos_trap_entry
.global hasard_rtos_vector_table
.global hasard_rtos_start_first

hasard_rtos_vector_table:
    .option push
    .option norvc
    .rept 116
    j hasard_rtos_trap_entry
    .endr
    .option pop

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
    csrr t2, fcsr
    sw t2, 128(sp)

    fsw f0,  144(sp)
    fsw f1,  148(sp)
    fsw f2,  152(sp)
    fsw f3,  156(sp)
    fsw f4,  160(sp)
    fsw f5,  164(sp)
    fsw f6,  168(sp)
    fsw f7,  172(sp)
    fsw f8,  176(sp)
    fsw f9,  180(sp)
    fsw f10, 184(sp)
    fsw f11, 188(sp)
    fsw f12, 192(sp)
    fsw f13, 196(sp)
    fsw f14, 200(sp)
    fsw f15, 204(sp)
    fsw f16, 208(sp)
    fsw f17, 212(sp)
    fsw f18, 216(sp)
    fsw f19, 220(sp)
    fsw f20, 224(sp)
    fsw f21, 228(sp)
    fsw f22, 232(sp)
    fsw f23, 236(sp)
    fsw f24, 240(sp)
    fsw f25, 244(sp)
    fsw f26, 248(sp)
    fsw f27, 252(sp)
    fsw f28, 256(sp)
    fsw f29, 260(sp)
    fsw f30, 264(sp)
    fsw f31, 268(sp)

    mv a0, sp
    csrr a1, mcause
    call hasard_rtos_trap_dispatch
    mv sp, a0

    lw t0, 0(sp)
    lw t1, 4(sp)
    csrw mepc, t0
    csrw mstatus, t1
    lw t2, 128(sp)
    fscsr t2

    flw f0,  144(sp)
    flw f1,  148(sp)
    flw f2,  152(sp)
    flw f3,  156(sp)
    flw f4,  160(sp)
    flw f5,  164(sp)
    flw f6,  168(sp)
    flw f7,  172(sp)
    flw f8,  176(sp)
    flw f9,  180(sp)
    flw f10, 184(sp)
    flw f11, 188(sp)
    flw f12, 192(sp)
    flw f13, 196(sp)
    flw f14, 200(sp)
    flw f15, 204(sp)
    flw f16, 208(sp)
    flw f17, 212(sp)
    flw f18, 216(sp)
    flw f19, 220(sp)
    flw f20, 224(sp)
    flw f21, 228(sp)
    flw f22, 232(sp)
    flw f23, 236(sp)
    flw f24, 240(sp)
    flw f25, 244(sp)
    flw f26, 248(sp)
    flw f27, 252(sp)
    flw f28, 256(sp)
    flw f29, 260(sp)
    flw f30, 264(sp)
    flw f31, 268(sp)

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
    lw t2, 128(sp)
    fscsr t2
    flw f0,  144(sp)
    flw f1,  148(sp)
    flw f2,  152(sp)
    flw f3,  156(sp)
    flw f4,  160(sp)
    flw f5,  164(sp)
    flw f6,  168(sp)
    flw f7,  172(sp)
    flw f8,  176(sp)
    flw f9,  180(sp)
    flw f10, 184(sp)
    flw f11, 188(sp)
    flw f12, 192(sp)
    flw f13, 196(sp)
    flw f14, 200(sp)
    flw f15, 204(sp)
    flw f16, 208(sp)
    flw f17, 212(sp)
    flw f18, 216(sp)
    flw f19, 220(sp)
    flw f20, 224(sp)
    flw f21, 228(sp)
    flw f22, 232(sp)
    flw f23, 236(sp)
    flw f24, 240(sp)
    flw f25, 244(sp)
    flw f26, 248(sp)
    flw f27, 252(sp)
    flw f28, 256(sp)
    flw f29, 260(sp)
    flw f30, 264(sp)
    flw f31, 268(sp)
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

fn dispatch_line(code: usize) {
    if code == TIMER_LINE {
        let next = cycles_now().wrapping_add(TICK_DELTA);
        unsafe { write_compare(next); }
        let now = TICKS.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
        PREEMPT_COUNT.fetch_add(1, Ordering::Relaxed);
        #[cfg(feature = "time")]
        crate::time_driver::on_tick(now as u64);
        // clear pending bit for timer line
        unsafe { write8(clicint(TIMER_LINE, CLICINT_IP), 0); }
        return;
    }
    if code < ECLIC_LINES {
        let h = HANDLERS[code].load(Ordering::Relaxed);
        if h != 0 {
            let f: IrqHandler = unsafe { core::mem::transmute::<usize, IrqHandler>(h) };
            unsafe { f(); }
        }
        unsafe { write8(clicint(code, CLICINT_IP), 0); }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn hasard_rtos_trap_dispatch(sp: usize, mcause: usize) -> usize {
    let is_irq = (mcause & 0x8000_0000) != 0;
    let code = mcause & 0x3FF;
    if is_irq {
        if code == 11 {
            // generic machine-external: scan pending enabled lines
            let mut i = 0usize;
            let mut found = None;
            while i < ECLIC_LINES {
                let ip = unsafe { read8(clicint(i, CLICINT_IP)) };
                let ie = unsafe { read8(clicint(i, CLICINT_IE)) };
                if ip & 1 != 0 && ie & 1 != 0 { found = Some(i); break; }
                i += 1;
            }
            if let Some(line) = found {
                let is_tick = line == TIMER_LINE;
                dispatch_line(line);
                if is_tick { return crate::sched::schedule_on_trap(sp, true); }
            }
            return sp;
        }
        let is_tick = code == TIMER_LINE;
        dispatch_line(code);
        if is_tick { return crate::sched::schedule_on_trap(sp, true); }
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
    // SAFETY: configures ECLIC + SYSTIMER for RTOS-owned mode.
    unsafe {
        let ctlbits = (read32(CLICINFO) >> 21) & 0xf;
        write8(CLICCFG, (ctlbits as u8) << 1);
        write8(MINTTHRESH, 0);
        let mut line = 0usize;
        while line < ECLIC_LINES {
            write8(clicint(line, CLICINT_IE), 0);
            write8(clicint(line, CLICINT_IP), 0);
            write8(clicint(line, CLICINT_ATTR), 0);
            write8(clicint(line, CLICINT_CTL), 0);
            line += 1;
        }

        // timer line priority
        let nlbits = ctlbits;
        let shift = 8u32.saturating_sub(nlbits);
        let pri: u8 = if shift >= 8 { 1 } else { 1u8 << shift };
        write8(clicint(TIMER_LINE, CLICINT_ATTR), 0);
        write8(clicint(TIMER_LINE, CLICINT_CTL), pri);
        write8(clicint(TIMER_LINE, CLICINT_IP), 0);
        write8(clicint(TIMER_LINE, CLICINT_IE), 1);

        // systimer: CLKSRC=system clock, running
        write32(MTIMECTL, MTIMECTL_CLKSRC);
        let next = cycles_now().wrapping_add(TICK_DELTA);
        write_compare(next);

        // core CSRs
        asm!("csrs mie, {0}", in(reg) 1usize << 11, options(nostack, nomem));
        // mtvec CLIC mode + MTVT
        let entry = hasard_rtos_trap_entry as *const () as usize;
        asm!("csrw mtvec, {0}", in(reg) entry | 0x3, options(nostack, nomem));
        let mtvt = hasard_rtos_vector_table as *const () as usize;
        asm!("csrw 0x307, {0}", in(reg) mtvt, options(nostack, nomem));
        // mstatus.FS = Initial
        let mut mstatus: usize;
        asm!("csrr {0}, mstatus", out(reg) mstatus, options(nomem, nostack));
        mstatus &= !(0x3 << 13);
        mstatus |= 1 << 13;
        asm!("csrw mstatus, {0}", in(reg) mstatus, options(nomem, nostack));
    }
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

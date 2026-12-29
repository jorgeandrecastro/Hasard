//! RISC-V / T-Head E907 port (BL61x, RV32IMAFC, single hart).
//!
//! Sources (no invented registers/symbols):
//! - Stack alignment 16 bytes: RISC-V psABI.
//! - UART0 MMIO base 0x2000_A000: `hasard-bl61x-pac/src/memory_map.rs` (`UART0_BASE`).
//! - UART data_write @0x88, fifo_config_1 @0x84, transmit_count bits 0:5:
//!   `hasard-bl61x-pac/src/uart.rs`, `uart/fifo_config_1.rs`; same condition as
//!   `hasard-bl61x-hal/src/uart.rs` write().
//! - CLIC MMIO base/offsets/layout (`0xE080_0000`, CLICCFG/INFO/MINTTHRESH/INT IP/IE/ATTR/CTL,
//!   4-byte stride, 80 lines): `hasard-bl61x-hal/src/interrupt.rs` (BL616, SDK core_rv32.h/system_bl616.c).
//! - mtvec CLIC mode (low bits = 3), MTVT CSR 0x307, MXSTATUS 0x7c0 (THEADISAEE bit22 + MM bit15),
//!   MEXSTATUS 0x7E1 clear SPUSHEN/SPSWAPEN bits 16-17, mstatus.FS Initial (bits 13-14 = 01),
//!   mie.MEIE bit11, mstatus.MIE bit3: `hasard-bl61x-hal/src/interrupt.rs` init().
//! - TIMER0 config (XTAL clk src 3, divider, upcount, cgen_s1a_timer, compare regs):
//!   `hasard-bl61x-hal/src/time_driver.rs` and `hasard-bl61x-pac/src/timer*.rs`.
//! - TIMER0_CH0 CLIC line 52: `hasard-bl61x-pac/src/interrupt.rs` (`TIMER0_CH0 = 52`).
//! - CORET line 7 avoided (re-trap issue): `hasard-bl61x-hal/src/time_driver.rs` comment.
//! - FPU save required on preemption: RV32IMAFC target. mstatus.FS set Initial as HAL does.
//! - M-mode ecall exception code 11 (RISC-V privileged spec) used for voluntary yield.
//!
//! Not hardware-validated.

use core::arch::{asm, global_asm};
use core::cell::UnsafeCell;
#[cfg(not(feature = "portable-atomic"))]
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};
#[cfg(feature = "portable-atomic")]
use portable_atomic::{AtomicBool, AtomicU32, Ordering};

use hasard_bl61x_pac as pac;

pub const STACK_WORDS: usize = 2048; // 8 KiB per task
pub const STACK_CANARY: usize = 0xDEAD_C0DE;

const UART_FIFO_WDATA_OFFSET: usize = 0x88;
const UART_FIFO_CFG1_OFFSET: usize = 0x84;

// CLIC (source: hasard-bl61x-hal/src/interrupt.rs)
const CLIC_BASE: usize = 0xE080_0000;
const CLICCFG: usize = CLIC_BASE;
const CLICINFO: usize = CLIC_BASE + 0x4;
const MINTTHRESH: usize = CLIC_BASE + 0x8;
const CLICINT_BASE: usize = CLIC_BASE + 0x1000;
const CLICINT_IP: usize = 0;
const CLICINT_IE: usize = 1;
const CLICINT_ATTR: usize = 2;
const CLICINT_CTL: usize = 3;
const CLIC_LINES: usize = 80;

// TIMER0 compare 0 / CLIC line 52 (source: PAC interrupt.rs TIMER0_CH0 = 52)
const TIMER0_CH0_LINE: usize = 52;
const TIMER_CLKSRC_XTAL: u8 = 3; // time_driver.rs
const XTAL_HZ: u32 = 40_000_000;
const TICK_DIV: u32 = 1_000_000; // 1MHz counter (XTAL_HZ/TICK_DIV-1 == 39)
pub const TICK_HZ: u32 = 100;        // 10ms tick
const TICK_DELTA: u32 = TICK_DIV / TICK_HZ;

static TICKS: AtomicU32 = AtomicU32::new(0);
static PREEMPT_COUNT: AtomicU32 = AtomicU32::new(0);

type IrqHandler = unsafe extern "C" fn();
static mut IRQ_HANDLERS: [usize; CLIC_LINES] = [0; CLIC_LINES];

pub fn bind_irq(line: usize, handler: IrqHandler, priority: u8) {
    if line >= CLIC_LINES { return; }
    let nlbits = unsafe { (read32(CLICINFO) >> 21) & 0xf };
    let shift = 8u32.saturating_sub(nlbits);
    let pri: u8 = if shift >= 8 { priority.max(1) } else { priority.max(1) << shift };
    // SAFETY: CLIC MMIO + handler table (single-core init discipline).
    unsafe {
        IRQ_HANDLERS[line] = handler as *const () as usize;
        write8(clicint(line, CLICINT_IP), 0);
        write8(clicint(line, CLICINT_ATTR), 0);
        write8(clicint(line, CLICINT_CTL), pri);
        write8(clicint(line, CLICINT_IE), 1);
    }
}

pub fn enable_irq(line: usize, en: bool) {
    if line >= CLIC_LINES { return; }
    // SAFETY: CLIC MMIO.
    unsafe { write8(clicint(line, CLICINT_IE), if en { 1 } else { 0 }); }
}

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

#[inline(always)]
unsafe fn write8(addr: usize, value: u8) { unsafe { core::ptr::write_volatile(addr as *mut u8, value) } }
#[inline(always)]
unsafe fn read8(addr: usize) -> u8 { unsafe { core::ptr::read_volatile(addr as *const u8) } }
#[inline(always)]
unsafe fn write32(addr: usize, value: u32) { unsafe { core::ptr::write_volatile(addr as *mut u32, value) } }
#[inline(always)]
unsafe fn read32(addr: usize) -> u32 { unsafe { core::ptr::read_volatile(addr as *const u32) } }
#[inline(always)]
fn clicint(line: usize, offset: usize) -> usize { CLICINT_BASE + line * 4 + offset }

pub fn ticks() -> u32 { TICKS.load(Ordering::Relaxed) }
pub fn preempt_count() -> u32 { PREEMPT_COUNT.load(Ordering::Relaxed) }

fn cs_enter() -> usize {
    let m: usize;
    // SAFETY: clear mstatus.MIE (bit 3) for critical section (RISC-V priv spec; HAL uses same bit).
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

/// Frame (272 bytes, 16-byte aligned).
/// 0:mepc 4:mstatus 8:ra 12:gp 16:tp 20:t0 24:t1 28:t2 32:s0 36:s1
/// 40:a0 44:a1 48:a2 52:a3 56:a4 60:a5 64:a6 68:a7
/// 72:s2 76:s3 80:s4 84:s5 88:s6 92:s7 96:s8 100:s9 104:s10 108:s11
/// 112:t3 116:t4 120:t5 124:t6 128:fcsr 132:pad 136:pad 140:pad
/// 144..271: f0-f31 (32*4=128)
pub fn make_context(entry: usize, stack: &mut [usize; STACK_WORDS]) -> Context {
    let top = stack.as_ptr() as usize + core::mem::size_of_val(stack);
    let mut sp = top & !0xFusize;
    sp -= 272;
    let gp: usize;
    let tp: usize;
    // SAFETY: read current gp/tp so new task inherits linker/runtime gp/tp (RISC-V psABI / riscv-rt).
    unsafe { asm!("mv {}, gp", out(reg) gp, options(nomem, nostack)); }
    unsafe { asm!("mv {}, tp", out(reg) tp, options(nomem, nostack)); }
    // SAFETY: frame inside static stack, 16-byte aligned, 272 bytes zeroed then initialized.
    unsafe {
        let p = sp as *mut u32;
        core::ptr::write_bytes(p as *mut u8, 0, 272);
        core::ptr::write(p.add(0), entry as u32); // mepc
        // mstatus: MPIE=1 (bit7), MPP=Machine (bits 11-12 = 3), FS=Initial (bit13) (RISC-V priv spec; HAL sets FS).
        let mstatus: u32 = (1 << 7) | (3 << 11) | (1 << 13);
        core::ptr::write(p.add(1), mstatus);
        core::ptr::write(p.add(2), 0u32); // ra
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
    .rept 80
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

#[unsafe(no_mangle)]
pub extern "C" fn hasard_rtos_trap_dispatch(sp: usize, mcause: usize) -> usize {
    let is_irq = (mcause & 0x8000_0000) != 0;
    let code = mcause & 0x3FF;
    if is_irq {
        if code == TIMER0_CH0_LINE {
            // SAFETY: TIMER0 MMIO; ack compare1 and rearm next tick (same pattern as HAL time_driver.rs for ch0).
            unsafe {
                let t = pac::Timer::steal();
                let now = t.timer_tcr0().read().timer_tcr0_cnt().bits();
                t.timer_tmr0_0().write(|w| w.timer_tmr0_0().bits(now.wrapping_add(TICK_DELTA)));
                t.timer_ticr0().write(|w| w.timer_tclr0_0().set_bit());
            }
            let now = TICKS.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
            PREEMPT_COUNT.fetch_add(1, Ordering::Relaxed);
            // SAFETY: CLIC MMIO line 52.
            unsafe { write8(clicint(TIMER0_CH0_LINE, CLICINT_IP), 0); }
            #[cfg(feature = "time")]
            crate::time_driver::on_tick(now as u64);
            return crate::sched::schedule_on_trap(sp, true);
        }
        // other IRQ: dispatch registered handler if any, clear pending
        if code < CLIC_LINES {
            let h = unsafe { IRQ_HANDLERS[code] };
            if h != 0 {
                let f: IrqHandler = unsafe { core::mem::transmute::<usize, IrqHandler>(h) };
                unsafe { f(); }
            }
            unsafe { write8(clicint(code, CLICINT_IP), 0); }
        }
        return sp;
    }
    // exception
    if code == 11 {
        // M-mode ecall = voluntary yield. Advance mepc past ecall (4 bytes).
        // SAFETY: sp points to saved frame.
        unsafe {
            let frame = sp as *mut u32;
            let mepc = core::ptr::read(frame.add(0));
            core::ptr::write(frame.add(0), mepc.wrapping_add(4));
        }
        return crate::sched::schedule_on_trap(sp, false);
    }
    // unknown trap: park
    loop { core::hint::spin_loop(); }
}

pub fn init_tick() {
    // SAFETY: configures CLIC/TIMER0/CSRs for RTOS-owned mode (exclusive; no HAL _clic/time-driver active).
    unsafe {
        // Enable timer clock gate (as time_driver.rs init)
        let glb = pac::Glb::steal();
        glb.cgen_cfg1().modify(|_, w| w.cgen_s1a_timer().set_bit());

        let t = pac::Timer::steal();
        t.timer_tcer().modify(|_, w| w.timer0_en().clear_bit());
        t.timer_tccr().modify(|_, w| w.timer_cs_0().bits(TIMER_CLKSRC_XTAL));
        let div = (XTAL_HZ / TICK_DIV - 1) as u8; // 39
        t.timer_tcdr().modify(|_, w| w.timer_tcdr0().bits(div));
        t.timer_tcmr().modify(|_, w| w.timer0_mode().set_bit()); // upcount
        // clear counter/loaders: set preload to 0 by resetting tmr? safest: arm compare from current count after enable.
        t.timer_ticr0().write(|w| w.timer_tclr0_0().set_bit());
        t.timer_tier0().modify(|_, w| w.timer_tier0_0().clear_bit());
        t.timer_tcer().modify(|_, w| w.timer0_en().set_bit());
        let now = t.timer_tcr0().read().timer_tcr0_cnt().bits();
        t.timer_tmr0_0().write(|w| w.timer_tmr0_0().bits(now.wrapping_add(TICK_DELTA)));
        t.timer_ticr0().write(|w| w.timer_tclr0_0().set_bit());
        t.timer_tier0().modify(|_, w| w.timer_tier0_0().set_bit());

        // CLIC init (as HAL interrupt.rs init)
        let ctlbits = (read32(CLICINFO) >> 21) & 0xf;
        let _ = ctlbits;
        write32(CLICCFG, ctlbits << 1); // NLBIT
        write32(MINTTHRESH, 0);
        let mut line = 0usize;
        while line < CLIC_LINES {
            write8(clicint(line, CLICINT_IE), 0);
            write8(clicint(line, CLICINT_IP), 0);
            write8(clicint(line, CLICINT_ATTR), 0);
            write8(clicint(line, CLICINT_CTL), 0);
            line += 1;
        }
        // bind TIMER0_CH0 line 52: priority default (level 1 encoded), non-vectored (ATTR=0, like HAL).
        let nlbits = ctlbits;
        let shift = 8u32.saturating_sub(nlbits);
        let pri: u8 = if shift >= 8 { 1 } else { 1u8 << shift };
        // SAFETY: CLIC MMIO.
        write8(clicint(TIMER0_CH0_LINE, CLICINT_ATTR), 0);
        write8(clicint(TIMER0_CH0_LINE, CLICINT_CTL), pri);
        write8(clicint(TIMER0_CH0_LINE, CLICINT_IP), 0);
        write8(clicint(TIMER0_CH0_LINE, CLICINT_IE), 1);

        // Core/CSR setup (as HAL init)
        // mie.MEIE bit 11
        asm!("csrs mie, {0}", in(reg) 1usize << 11, options(nostack, nomem));
        // MXSTATUS 0x7c0: set THEADISAEE(bit22)+MM(bit15)
        let mut mxstatus: usize;
        asm!("csrr {0}, 0x7c0", out(reg) mxstatus, options(nomem, nostack));
        mxstatus |= (1 << 22) | (1 << 15);
        asm!("csrw 0x7c0, {0}", in(reg) mxstatus, options(nomem, nostack));
        // MEXSTATUS 0x7e1: clear SPUSHEN/SPSWAPEN bits 16-17
        let mut mexstatus: usize;
        asm!("csrr {0}, 0x7e1", out(reg) mexstatus, options(nomem, nostack));
        mexstatus &= !(0x3 << 16);
        asm!("csrw 0x7e1, {0}", in(reg) mexstatus, options(nomem, nostack));
        // mtvec = trap entry | 3 (CLIC mode)
        let entry = hasard_rtos_trap_entry as *const () as usize;
        asm!("csrw mtvec, {0}", in(reg) entry | 0x3, options(nostack, nomem));
        // MTVT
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
    // SAFETY: ecall triggers M-mode exception code 11 handled by our trap; full context saved/restored.
    unsafe { asm!("ecall", options(nomem, nostack)); }
}

/// # Safety
/// `sp` must be a valid context frame produced by `make_context` inside a static stack.
pub unsafe fn start_first(sp: usize) -> ! {
    // SAFETY: starts first task by loading prepared trap frame and mret.
    unsafe { hasard_rtos_start_first(sp) }
}

pub fn wfi() {
    // SAFETY: wait for interrupt; used by idle task only.
    unsafe { core::arch::asm!("wfi", options(nomem, nostack)); }
}

pub fn irq_disable() -> usize { cs_enter() }
pub fn irq_restore(prev: usize) { cs_exit(prev) }


pub fn trace_byte(uart_base: usize, b: u8) {
    // SAFETY: uart_base is valid UART MMIO base (BL616 UART0 0x2000_A000). Offsets per PAC.
    unsafe {
        let fifo_cfg1 = (uart_base + UART_FIFO_CFG1_OFFSET) as *const u32;
        let mut spins = 0u32;
        while (core::ptr::read_volatile(fifo_cfg1) & 0x3F) == 0 {
            core::hint::spin_loop();
            spins += 1;
            if spins > 200_000 { break; }
        }
        core::ptr::write_volatile((uart_base + UART_FIFO_WDATA_OFFSET) as *mut u32, b as u32);
    }
}

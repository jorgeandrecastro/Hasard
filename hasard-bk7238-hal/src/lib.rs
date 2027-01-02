//! Minimal HAL for the Beken BK7238 (standalone port, Hasard layout).
//!
//! Scope: boot runtime (`rt` feature), pin helpers for the XH-WB3S
//! board routing (I2C2 on P24/P26, UART2 logs on P0/P1, LED on P6),
//! a polling I2C2 master (embedded-hal blocking and async-ready
//! traits), polling UART2 logs plus a UART1 bootloader-console helper,
//! a free-running TIMER0 microsecond time driver extended to 64 bits
//! for `hasard-time` users, a shared TIMER1/TIMER2 IRQ dispatcher
//! ([`timer`]), minimal PWM group support ([`pwm`], timing mapping
//! validated on XH-WB3S P6-P9), and watchdog refresh (`wdt::feed`).
//! Minimal ICU IRQ dispatch is available via [`interrupt`] (ARM IRQ
//! trampoline in `rt`, line-based handlers, FIQ kept masked); async
//! transfers still poll.
//!
//! Building runnable firmware uses the Tier-3 thumbv5te target:
//!
//! ```text
//! cargo +nightly build -Z build-std=core --target thumbv5te-none-eabi \
//!   --features critical-section-impl,time-driver --example quirky --release
//! ```
//!
//! Library-only checks work on any no_std target (the PAC registers are
//! target-independent); `thumbv7em-none-eabihf` in CI is a generic
//! compile check, not this chip's core.

#![no_std]

pub use hasard_bk7238_pac as pac;

#[cfg(feature = "rt")]
pub mod rt;

pub mod adc;
pub mod gpio;
pub mod i2c;
pub mod interrupt;
pub mod pwm;
pub mod time_driver;
pub mod timer;
pub mod uart;
pub mod wdt;

#[cfg(feature = "critical-section-impl")]
mod critical_section_impl {
    struct CriticalSection;

    critical_section::set_impl!(CriticalSection);

    /// SAFETY: acquires by saving CPSR and masking IRQ+FIQ (bits 6-7
    /// of the control field); releases by restoring the saved CPSR
    /// control bits. Runs in the native 32-bit state because Thumb MSR cannot write
    /// the CPSR control field on this core generation.
    unsafe impl critical_section::Impl for CriticalSection {
        unsafe fn acquire() -> u32 {
            unsafe {
                let state: u32;
                core::arch::asm!(
                    ".arm",
                    "mrs r0, cpsr",
                    "orr r1, r0, #0xc0",
                    "msr cpsr_c, r1",
                    ".thumb",
                    out("r0") state,
                    out("r1") _,
                    options(nostack),
                );
                state
            }
        }

        unsafe fn release(state: u32) {
            unsafe {
                core::arch::asm!(
                    ".arm",
                    "msr cpsr_c, r0",
                    ".thumb",
                    in("r0") state,
                    options(nostack),
                );
            }
        }
    }
}

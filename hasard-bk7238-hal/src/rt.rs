//! Boot runtime for the BK7238 classic exception model.
//!
//! The core resets into SVC mode in its native 32-bit state, fetching from a vector
//! table whose entries branch indirectly (the SDK `boot_vectors.S`
//! pattern). This module emits that table plus a reset handler that
//! sets up per-mode stacks, copies `.data` from flash to SRAM, zeroes
//! `.bss`, and calls the application `main` (a no-mangle
//! `extern "C" fn main() -> !` provided by the binary crate).
//!
//! All exception-entry handlers default to an infinite loop: the
//! minimal HAL is polling-only and never enables IRQ/FIQ sources in
//! the ICU. Wiring real handlers is future HAL work.

use core::arch::global_asm;

global_asm!(
    r#"
    .section .vectors, "ax"
    .global _vector_start
    .arm
_vector_start:
    b reset_handler
    ldr pc, _undefined_instruction
    ldr pc, _software_interrupt
    ldr pc, _prefetch_abort
    ldr pc, _data_abort
    ldr pc, _not_used
    ldr pc, _irq
    ldr pc, _fiq

_undefined_instruction: .word default_handler
_software_interrupt:    .word default_handler
_prefetch_abort:        .word default_handler
_data_abort:            .word default_handler
_not_used:              .word default_handler
_irq:                   .word default_handler
_fiq:                   .word default_handler

    .section .text.reset, "ax"
    .global reset_handler
    .arm
    .type reset_handler, %function
reset_handler:
    @ Raw startup diagnostic: use UART1/P11 before touching Rust
    @ state or peripheral drivers.  A visible "R" proves that the
    @ bootloader reached reset_handler.
    ldr r0, =0x00802000
    ldr r1, [r0, #0x00]
    orr r1, r1, #0x01
    str r1, [r0, #0x00]
    ldr r1, [r0, #0x08]
    bic r1, r1, #0x01
    str r1, [r0, #0x08]
    ldr r1, [r0, #0x0c]
    bic r1, r1, #0x02
    str r1, [r0, #0x0c]

    ldr r0, =0x00802880
    ldr r1, [r0]
    bic r1, r1, #(3 << 22)
    str r1, [r0]
    ldr r0, =0x0080282c
    mov r1, #0x78
    str r1, [r0]

    ldr r0, =0x00802100
    ldr r1, =0x0000E01B
    str r1, [r0, #0x00]
    mov r1, #0
    str r1, [r0, #0x04]
    mov r1, #82
5:  ldr r4, [r0, #0x08]
    tst r4, #(1 << 17)
    beq 5b
    str r1, [r0, #0x0c]
    @ SVC stack first (reset mode), then the privileged modes that
    @ share the small stack below it. I/F bits set (0xC0) throughout:
    @ polling only, interrupts stay masked.
    ldr sp, =_stack_top
    msr cpsr_c, #0xD2
    ldr sp, =_irq_stack_top
    msr cpsr_c, #0xD1
    ldr sp, =_irq_stack_top
    msr cpsr_c, #0xD7
    ldr sp, =_irq_stack_top
    msr cpsr_c, #0xDB
    ldr sp, =_irq_stack_top
    msr cpsr_c, #0xD3

    @ Copy .data from flash (LMA) to SRAM (VMA).
    ldr r0, =_sidata
    ldr r1, =_sdata
    ldr r2, =_edata
1:  cmp r1, r2
    bhs 2f
    ldr r3, [r0], #4
    str r3, [r1], #4
    b 1b
2:
    @ Zero .bss.
    ldr r1, =_sbss
    ldr r2, =_ebss
    mov r0, #0
3:  cmp r1, r2
    bhs 4f
    str r0, [r1], #4
    b 3b
4:
    bl main
    b 4b

    .type default_handler, %function
default_handler:
    b default_handler

    .thumb
    "#
);

/// Entry-point contract marker: applications must provide
/// `#[no_mangle] pub extern "C" fn main() -> !`.
pub fn entry_contract() {}

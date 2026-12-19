    .section .bss.freertos_irq_stack,"aw",@nobits
    .balign 16
    .global __freertos_irq_stack
    .type __freertos_irq_stack, @object
__freertos_irq_stack:
    .zero 4096
    .size __freertos_irq_stack, 4096

    .global __freertos_irq_stack_top
    .type __freertos_irq_stack_top, @object
    .set __freertos_irq_stack_top, __freertos_irq_stack + 4096

    .section .bss.trapinfo,"aw",@nobits
    .balign 4
    .global hasard_trap_mcause
hasard_trap_mcause: .word 0
    .global hasard_trap_mepc
hasard_trap_mepc:   .word 0
    .global hasard_trap_mtval
hasard_trap_mtval:  .word 0

    .section .text.hasard_debug_trap,"ax",@progbits
    .balign 4
    .global hasard_debug_trap
    .type hasard_debug_trap, @function
hasard_debug_trap:
    csrr t0, mcause
    la   t1, hasard_trap_mcause
    sw   t0, 0(t1)
    csrr t0, mepc
    la   t1, hasard_trap_mepc
    sw   t0, 0(t1)
    csrr t0, mtval
    la   t1, hasard_trap_mtval
    sw   t0, 0(t1)
    la   sp, __freertos_irq_stack_top
    call hasard_trap_report
1:  j 1b
    .size hasard_debug_trap, .-hasard_debug_trap

    .section .text.hasard_early_trap,"ax",@progbits
    .balign 4
    .global hasard_early_trap
    .type hasard_early_trap, @function
hasard_early_trap:
    csrr a0, mcause
    csrr a1, mepc
    csrr a2, mtval
    la sp, __freertos_irq_stack_top
    call hasard_trap_report_c
1:  j 1b
    .size hasard_early_trap, .-hasard_early_trap

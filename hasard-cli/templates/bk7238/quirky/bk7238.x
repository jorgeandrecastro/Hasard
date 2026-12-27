/* BK7238 linker layout, adapted from the SDK build/bk7238_bsp.lds
 * (Beken FreeRTOS SDK 3.0.x): vectors + code execute XIP from flash at
 * VMA 0x0001_0000 (the SDK offsets the app window by 0x10000; packing
 * tools account for the RBL header in front of it), data runs in SRAM
 * at 0x0040_0100. The stock bootloader copies .data per the image
 * segment table produced from this ELF by the packing tool. */

OUTPUT_FORMAT("elf32-littlearm", "elf32-littlearm", "elf32-littlearm")
OUTPUT_ARCH(arm)
ENTRY(_vector_start)

MEMORY
{
    FLASH : ORIGIN = 0x00010000, LENGTH = 1912K
    RAM   : ORIGIN = 0x00400100, LENGTH = 256K - 0x100
}

_vector_start = ORIGIN(FLASH);

SECTIONS
{
    .vectors :
    {
        KEEP(*(.vectors))
    } > FLASH

    .text :
    {
        *(.text)
        *(.text.*)
        *(.stub)
        . = ALIGN(4);
        __preinit_array_start = .;
        KEEP(*(.preinit_array))
        __preinit_array_end = .;
        . = ALIGN(4);
        __init_array_start = .;
        KEEP(*(SORT(.init_array.*)))
        KEEP(*(.init_array))
        __init_array_end = .;
        . = ALIGN(4);
        __fini_array_start = .;
        KEEP(*(SORT(.fini_array.*)))
        KEEP(*(.fini_array))
        __fini_array_end = .;
        /* .gnu.warning sections are handled specially by elf32.em. */
        *(.gnu.warning)
        *(.gnu.linkonce.t*)
    } > FLASH

    .rodata :
    {
        *(.rodata)
        *(.rodata.*)
        *(.gnu.linkonce.r*)
    } > FLASH

    .ARM.exidx :
    {
        __exidx_start = .;
        *(.ARM.exidx*)
        *(.gnu.linkonce.armexidx.*)
        __exidx_end = .;
    } > FLASH

    .data :
    {
        _sdata = .;
        *(.data)
        *(.data.*)
        *(.sdata)
        *(.gnu.linkonce.d*)
        SORT(CONSTRUCTORS)
        _edata = .;
    } > RAM AT > FLASH
    _sidata = LOADADDR(.data);

    .bss :
    {
        _sbss = .;
        *(.bss)
        *(.bss.*)
        *(.sbss)
        *(.dyn*bss)
        *(COMMON)
        . = ALIGN(4);
        _ebss = .;
    } > RAM

    /* Stacks carved from the top of RAM: SVC (where reset code and
     * main run) at the very top, IRQ just below it. FIQ/abort modes
     * share the IRQ stack area (unused by the polling HAL).
     * _stack_top is the initial SVC SP. */
    _stack_top = ORIGIN(RAM) + LENGTH(RAM);
    _irq_stack_top = _stack_top - 0x400;

    /DISCARD/ :
    {
        *(.note*)
        *(.comment)
    }
}

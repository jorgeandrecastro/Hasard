    .text
    .global portasmHANDLE_INTERRUPT
    .type portasmHANDLE_INTERRUPT, @function
portasmHANDLE_INTERRUPT:
    /* default: no external IRQ dispatch; scheduler uses mtimer path */
    ret

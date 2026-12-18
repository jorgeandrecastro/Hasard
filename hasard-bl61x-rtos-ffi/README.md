# hasard-bl61x-rtos-ffi

WIP FreeRTOS/SDK C-FFI bring-up primitives for BL61x (Bouffalo BL616/BL618).

This crate packages the C/ASM pieces needed to boot a FreeRTOS-based WiFi/runtime
bring-up from Rust on BL61x. It is **not hardware-validated as a stable API**.

## Credits / Licenses

- FreeRTOS kernel portable files (`csrc/port.c`, `csrc/portASM.S`, and FreeRTOS
  headers/config expectations) are based on FreeRTOS Kernel sources and retain
  their upstream MIT license headers.
- `csrc/rtos_al.c` is adapted from Bouffalo Lab's `bouffalo_sdk`
  (`components/wireless/wifi6/macsw_os_adapter/src/rtos_al.c`) for build/use in
  this project; Bouffalo SDK licensing/credits apply to that upstream code.
- Other glue files in this crate were written for Hasard integration.

Bouffalo SDK: https://github.com/bouffalolab/bouffalo_sdk
FreeRTOS Kernel: https://www.freertos.org/

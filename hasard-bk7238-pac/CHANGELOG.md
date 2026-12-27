# Changelog

## 0.1.0

- Initial PAC for the Beken BK7238 (Wi-Fi + BLE SoC, Thumb-capable
  32-bit core of an older generation), standalone port in the Hasard
  repository layout: not compatible with the RISC-V executor/time
  crates of this repository (register definitions only, no runtime).
- SVD generated from the Beken FreeRTOS SDK 3.0.x headers (BK7238 view)
  by `tools/sdk2svd.py`: 19 peripheral instances (incl. derived UART2),
  291 registers, 1038 fields, 26 IRQ/FIQ lines. Cross-checked against
  the BK7238 datasheet (DS-BK7238-E15 V2.1) peripheral list.
- Hand-written `src/memory_map.rs` (ITCM/RAM layout, APB bases,
  `IRQ_*`/`FIQ_*` constants), verified against the SVD by
  `tools/check_memory_map.py` and `tools/check_interrupts.py`.
- Generation pipeline `./generate.sh` (svd2rust 0.37.1 + form; codegen
  from an interrupt-stripped SVD copy and post-processing by
  `tools/strip_interrupts.py` / `tools/drop_interrupt_module.py`, since
  the default rendering targets a different core profile).
  Release builds validated for the generic bare-metal check target
  (with/without default features) and for the host.
- Companion HAL `hasard-bk7238-hal` 0.1.0 provides the boot runtime
  and polling drivers; the `quirky` example was validated on NiceMCU
  XH-WB3S hardware (I2C2 OLED, UART2 logs, TIMER0 tick, watchdog feed,
  gpio/LED).
- Documented limitations: no runtime/boot code in this crate (provided
  by the companion HAL), field access/reset unknown from the headers
  (read-write, no reset), family-header bits kept as defined,
  SECURITY/radio register blocks excluded, and the TIMER live
  read-value registers (`TIMER0_2_READ_VALUE` at +0x14 and the
  timer3-5 equivalent) are absent from the generated register block
  (the HAL accesses TIMER0_2_READ_VALUE volatile at `TIMER_BASE + 0x14`;
  see README).

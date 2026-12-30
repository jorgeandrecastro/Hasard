# Changelog

## 0.1.4

- Documentation: mark the crate status as the 0.1.4 release and keep the
  hardware-validation status aligned with the HAL. No register API change.

## 0.1.3

- Docs: SPI0 path also hardware-validated (CLI `st7789v` template).
  No code change.


## 0.1.2

- Docs: the async ECLIC/IRQ path (through the HAL) is now also
  hardware-validated (`quirky-async` template). No code change.

## 0.1.1

- Docs: mark the I2C0/GPIO/RCU register path as hardware-validated
  through the HAL (`gd32vw553`/`quirky` template on a GD32VW553-IOT-V2
  style board). No code change.

## 0.1.0

- Initial PAC for the GigaDevice GD32VW553 (K/H variants share the register map).
- SVD generated from the GD32VW55x Firmware Library V1.6.0 SPL headers by
  `tools/sdk2svd.py`: 34 peripheral instances (incl. derivedFrom instances),
  464 registers, 1788 fields, 77 named ECLIC interrupts
  (`IRQn_Type` from `gd32vw55x.h`, values asserted during generation).
  Cross-checked against the Wi-Fi BLE SDK headers and Datasheet Rev1.5.
- Hand-written `src/memory_map.rs` (flash variants 2M/4M, ROM, SRAM0..3 320K,
  all peripheral bases incl. ECLIC/SysTimer/WIFI/BLE blocks without SPL registers),
  verified against the SVD by `tools/check_memory_map.py`.
- Generation pipeline `./generate.sh` (svd2rust 0.37.1 + form, no svdtools step:
  the generated SVD is complete), `riscv-rt` 0.18 / `riscv` 0.16.1 runtime,
  releases builds with/without `rt` validated, minimal `riscv-rt` link test done.
- Documented limitations: ECLIC dispatch with `riscv-rt` 0.18 (custom runtime
  needed), field access/reset unknown from SPL headers (read-write, no reset),
  TIMER1 32-bit vs TIMER0 16-bit blocks, WIFI interrupts-only (see README).

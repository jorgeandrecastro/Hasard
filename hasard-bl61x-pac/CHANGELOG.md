# Changelog

## 0.4.0

### Breaking changes

- Fix the BL616 I2C `config` register layout from the Bouffalo SDK:
  `slave_address` is now 10 bits at 8:17 and `packet_length` is 8 bits at
  20:27 (previously generated from the BL602/BL702 layout at 8:14 and
  16:23). `tools/sdk2svd.py` now corrects these fields during generation.
  Code that used the old `i2c::config` field positions must be updated,
  and the `slave_address` writer now takes a `u16`.

### Validation

- The corrected layout was validated on a BL616DK board through the HAL
  I2C driver: an SSD1306 OLED (Quirky sprite) initializes and displays
  correctly over `I2C0`. With 0.3.0, packets were programmed with the
  wrong address/length, every transfer was NACKed, and the display stayed
  black.

## Ecosystem rename - 2026-12-09

### Changed

- Renamed the ecosystem package and Rust library prefix from `hazard3-*` / `hazard3_*` to `hasard-*` / `hasard_*` for `hasard-bl61x-pac`. Package versions are unchanged.

## 0.3.0

- P1 DMA: 34 registers (14 global + 4 channels x 5), channels `C0..C3` at
  `0x100 + 0x100*n`; access and reset confirmed by the BL616/BL618 RM 0.95.
- P1 IR: replaced the BL602 block with the 9 registers of the BL616/BL618 IR
  receiver; the transmit registers, absent from the manual, were removed.
- P1 gating: `EMAC`, `AUADC` and `AUDAC` are gated behind `#[cfg(feature = "bl618")]`.
- P1 memory map: `tools/check_memory_map.py` compares `memory_map.rs` with the SVD
  and checks blocks not present in the SVD; `DVP2AXI1_BASE` and the GPIP/TIMER
  sizes were corrected.
- P1 access: registers whose fields are all read-only are generated read-only,
  and those whose fields are all write-only are generated write-only.
- Documentation: DMA/IR/lhal limits and the CLIC runtime are clarified in the
  READMEs.

## 0.1.0

- SVD completed from `bouffalo_sdk` (GLB, HBN, PDS, AON, CCI, MCU_MISC, TZC,
  TIMER, PWM, ...), IRQ table added.
- PAC skeleton: memory map (datasheet v2.5), `bl616` / `bl618` features,
  `generate.sh` pipeline (svdtools + svd2rust + form).
- PAC generated with svd2rust 0.37.1; invalid self re-exports fixed by
  `tools/fix_self_reexports.py`.
- `riscv-rt` 0.18 / `riscv` 0.16.1 runtime; release builds for `bl616` and
  `bl618` validated.

## 0.2.0

- P0 interrupts: `patches/interrupts.yaml` fixed (61 IRQs),
  `svd2rust-settings.yaml`, the `ExternalInterrupt` enum and a non-empty
  `device.x`; `riscv` becomes a mandatory dependency.
- P0 runtime: `memory.x` migrated to the `REGION_*` aliases of `riscv-rt` 0.18;
  linking a minimal binary with `#[external_interrupt]` validated.
- P0 placeholders: 12 `todo` registers removed, `TIMER.todo` replaced by
  `timer_tccr`; `tools/check_todos.py` and `tools/check_interrupts.py` added to CI.

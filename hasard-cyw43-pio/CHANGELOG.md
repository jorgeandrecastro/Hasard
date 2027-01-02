# Changelog

## 0.11.0 - 2027-01-02

### Changed

- Aligned `hasard-rp` dependency to `0.15.4` to avoid mixed-HAL dependency resolution in workspace/template builds.

## 0.10.2 - 2026-12-30

### Changed

- Aligned `hasard-rp` to `0.14.0` (adds opt-in `low-power-idle` feature).

## 0.10.1 - 2026-12-30

### Changed

- Aligned `hasard-rp` to `0.13.1` (same 0.13 API, includes the targeted
  `RESETS`/SHA-256 driver fixes).

## 0.10.0 - 2026-12-30

### Changed

- Aligned `hasard-cyw43` to `0.8.0` and `hasard-rp` to `0.11.0`.

## Ecosystem rename - 2026-12-09

### Changed

- Renamed the ecosystem package and Rust library prefix from `hazard3-*` / `hazard3_*` to `hasard-*` / `hasard_*` for `hasard-cyw43-pio`. Package versions are unchanged.
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.9.1 - 2026-12-07

### Changed

- Update `hasard-cyw43` to 0.7.2, `hasard-rp` to 0.9.1, and `hasard-futures` to 0.1.3.
- Update the `hasard-net-async` development dependency to 0.9.2.

## 0.9.0 - 2026-12-06

### Changed

- Update `hasard-rp` to 0.9.0; applications must use the matching HAL version.

## 0.8.3 - 2026-12-06

### Changed

- Update `hasard-cyw43` to 0.7.1, `hasard-rp` to 0.8.2, and `hasard-futures` to 0.1.2.
- Update the `hasard-net-async` development dependency to 0.9.1.

## 0.8.2

### Changed

- Update the `hasard-rp` dependency to 0.8.1, which exports the ST7789V PIO module.

## 0.8.0

### Changed

- Update the `hasard-rp` dependency to 0.8.0.

## 0.7.1 - 2026-12-05

### Changed

- Update the `hasard-rp` dependency to 0.7.1.
- Align PIO transport documentation and the Pico example with the `hasard-rp`
  0.7.1 release.

## 0.7.0 - 2026-12-01

### Breaking changes

- Update `hasard-cyw43` to 0.7.0 and `hasard-rp` to 0.6.0.
- Update the compatibility-test dependency `hasard-net-async` to 0.9.0.

## 0.6.0 - 2026-12-01

### Breaking changes

- Require `hasard-cyw43` 0.6 and `hasard-rp` 0.5; use compatible Hasard crate versions together.

### Changed

- Update the compatibility-test dependency to `hasard-net-async` 0.8.

## 0.5.1 - 2026-12-01

### Changed

- Clarify the crates.io description for RISC-V embedded systems, emphasizing async support where relevant.
- Harmonize README and changelog attribution, credits, and original license notices.

## 0.5.0 - 2026-11-28

### Breaking changes

- **Breaking:** rename the Rust library `cyw43_pio` to `hasard_cyw43_pio`; update imports and macro paths.
- Replace `embassy-futures` with `hasard-futures` 0.1; use `hasard-cyw43` 0.5 and `hasard-rp` 0.4.
- Use matching new Hasard dependency versions where applicable.

### Other changes

- Repository renamed to [`jorgeandrecastro/Hasard`](https://github.com/jorgeandrecastro/Hasard).
- Former `*-riscv` releases remain preserved on crates.io but are yanked and are not recommended for new dependency resolution.

- Rename package `cyw43-pio-riscv` to `hasard-cyw43-pio`.

## 0.2.1 - 2026-11-22

- Updated package alignment to `cyw43-riscv` 0.2.1.
- Added links to the Pico 2 W / ESP32-C3 ESP-NOW example and benchmark in the
  README, so the PIO transport package documents the hardware use case without
  embedding example binaries or benchmark artifacts in the crate binary.

## 0.2.0 - 2026-11-22

- Fork as `cyw43-pio-riscv`, retaining the `cyw43_pio` library name and using `embassy-rp-riscv` and `cyw43-riscv`.
- Updated dependency alignment for the RISC-V fork:
  - `cyw43-riscv` 0.2.0 for CYW43 and ESP-NOW action-frame support.
  - `embassy-rp-riscv` 0.2.0 for RP2350 RISC-V support.
  - `embassy-futures` 0.1.2 for the PIO transport implementation.
  - `embassy-net-riscv` 0.3.0 for the compatibility test dependency.
- Added README documentation for ESP-NOW hardware validation between the
  Pico 2 W/CYW43439 and an ESP32-C3 Mini.
- Fix deterministic single-bit corruption on RP2350 backplane reads by using two DMA channels (TX + RX). The single single-channel pattern raced with the PIO state machine in debug builds, causing the LSB of the last sampled word in `cmd_read` to be cleared.
- Breaking: `PioSpi::new` now takes two `dma::Channel` arguments (TX and RX) instead of one.
- Breaking: removed the `fixed` dependency. `PioSpi::new` and the `*_CLOCK_DIVIDER` constants use a `u32` clock divider with 16 integer and 8 fractional bits (the divider multiplied by 256).

The entries below describe the upstream `cyw43-pio` releases.

## 0.10.0 - 2026-03-10

- Updated to use new DMA `Channel` driver struct from embassy-rp
- Update cyw43 0.7.0
- Update embassy-rp 0.10.0

## 0.9.0 - 2025-11-27

- Select pio program based on core clock speed #4792

## 0.8.0 - 2025-08-28

- Bump cyw43 version

## 0.7.0 - 2025-08-26

## 0.6.0 - 2025-08-04

## 0.5.1 - 2025-07-16

## 0.5.0 - 2025-07-15

- Update embassy-rp to 0.5.0

## 0.3.0 - 2025-01-05

- Update embassy-time to 0.4.0
- Update cyw43 to 0.3.0
- Update embassy-rp to 0.3.0

## 0.2.0 - 2024-08-05

- Update to cyw43 0.2.0
- Update to embassy-rp 0.2.0

## 0.1.0 - 2024-01-11

- First release

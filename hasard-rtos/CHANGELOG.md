# Changelog

## 0.4.2 - 2026-12-30

### Documentation

- Harmonized RP2350 Hasard RISC-V branding across the README and source
  documentation. No scheduler API or implementation change.

## 0.4.1 - 2026-12-30

### Documentation

- Clarified the WIP and hardware-smoke status for the native RTOS ports
  and the SDK WiFi boundary. No scheduler API change.

## 0.4.0 - 2026-12-30

### Changed

- Aligned `hasard-time-queue-utils` to `0.3.3`.
- Clarified documentation status: this release is WIP, not
  production-ready, and remains outside the SDK WiFi bring-up path.

## 0.3.0

### Added

- `rp2350` port: RP2350 Hasard (RV32IMAC) using SIO `MTIME/MTIMECMP` (1 MHz) 10 ms tick, direct `mtvec` + `ecall` yield. HW-validated smoke on Pico 2 (2 tasks + mutex + `sleep/yield` + tick progression + GPIO25 LED blink).
- `pico2` `rtos-hasard-smoke` template wiring in `hasard-cli` (separate release).

### Changed

- `MAX_TASKS` is now per-port (`bl61x/esp32c3/gd32vw55x=12`, `rp2350=4`).

## 0.2.0

- Multi-port core (BL61x/ESP32-C3/GD32VW55x), time-driver integration, HW-validated smokes.

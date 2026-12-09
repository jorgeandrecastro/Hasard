# Changelog

## 0.9.1 - 2026-12-09

### Fixed

- Improved CH32V203C8T6 flashing: removed the redundant USB probe and added
  timeout recovery instructions to `flash.sh`.

## 0.8.1 - 2026-12-09

### Added

- Added `ch32v203c8t6` / `ssd1306` project generation for the CH32V203C8T6.
- Added I2C1 PB6/PB7 wiring, build, linker memory, raw binary and `wchisp`
  flashing support.

## Ecosystem rename - 2026-12-09

### Changed

- Renamed the ecosystem package and Rust library prefix from `hazard3-*` / `hazard3_*` to `hasard-*` / `hasard_*` for `hasard-cli`. Package versions are unchanged.
## 0.8.0 - 2026-12-08

### Added

- Add `esp32-c3` / `gc9a01` template using `hasard-gc9a01` 0.4.
  Includes SPI wiring, GC9A01 setup, display checks, and `cargo` / `espflash`
  instructions.

### Changed

- Update generated templates to `hasard-esp32-c3-hal` 0.4.0.

## 0.7.1 - 2026-12-07

### Changed

- Update templates to `hasard-rp` 0.9.1, `hasard-cyw43` 0.7.2,
  `hasard-cyw43-pio` 0.9.1, `hasard-esp32-c3-hal` 0.3.3,
  `hasard-executor` 0.4.2, and `hasard-time` 0.5.2.

## 0.7.0 - 2026-12-06

### Changed

- Update Pico 2 and Pico 2 W templates to `hasard-rp` 0.9.0.
- Update Pico 2 W templates to `hasard-cyw43-pio` 0.9.0.

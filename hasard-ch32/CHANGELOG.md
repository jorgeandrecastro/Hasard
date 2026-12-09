# Changelog

## 0.2.2 - 2026-12-09

### Added

- Added the CH32V203C8T6 SSD1306 I2C hardware example.
- Added the `i2c-irq` feature declaration and polling I2C compatibility fixes.
- Added the SYSTICK-backed `time-driver` configuration.

## 0.2.1 - 2026-12-09

### Added

- Added optional `hasard-time` integration with `Duration`, `Instant`, `Ticker`,
  `TimeoutError` and `Timer` re-exports.
- Added optional `hasard-executor` integration through the `executor-thread`
  feature and `executor` module.
- Added `unstable-pac` for applications that need direct `ch32-metapac` access.
- Added the `time-driver` feature backed by the CH32V203C8T6 64-bit SYSTICK.

## 0.2.0 - 2026-12-09

### Changed

- Replaced the previous direct-register scaffold with `ch32-metapac` 0.3.0.
- Added exact `CH32V203C8T6` package support.
- Added GPIO clock, GPIO configuration and `embedded-hal 1.0` GPIO traits.
- Added `riscv-rt` runtime support without enabling the unvalidated QingKe atomics.

## Ecosystem rename - 2026-12-09

### Changed

- Renamed the ecosystem package and Rust library prefix from `hazard3-*` / `hazard3_*` to `hasard-*` / `hasard_*` for `hasard-ch32`. Package versions are unchanged.
## 0.1.0

- Initial CH32V203 HAL scaffold.
- Uses QingKe V4B runtime support directly.
- Removed the separate PAC wrapper dependency.

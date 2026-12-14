# Changelog

## 0.5.0 - 2026-12-14

### Breaking changes

- Require `hasard-bl61x-pac` 0.4.0. Update projects pinned to
  `hasard-bl61x-hal` 0.4.0 / PAC 0.3.0.

### Fixed

- Use the corrected BL616 I2C `config` layout from PAC 0.4.0 (10-bit slave
  address at 8:17, packet length at 20:27). PAC 0.3.0 generated the
  BL602/BL702 layout (7-bit address at 8:14, packet length at 16:23), so
  I2C packets were programmed with the wrong address/length, devices such
  as SSD1306 were NACKed on every transfer, and the display stayed black.

### Validation

- Hardware-validated on a BL616DK board: the `hasard-cli` `bl616` /
  `quirky` firmware initializes an SSD1306 OLED over `I2C0` (GPIO14 SCL,
  GPIO11 SDA, `0x3C`) and displays the Quirky sprite.

## 0.4.0 - 2026-12-14

### Changed

- Reworked the BL616 I2C0 constructor around `i2c::Config`:
  `Config::new(xclk).frequency(...)`, with optional internal pull-ups and a
  configurable polling timeout.
- `I2c0` now implements both blocking and async `embedded-hal` I2C, maps
  errors to `embedded-hal` error kinds, and documents the supported packet
  shapes.
- Bus errors and cancellation reset the controller and run a bus clear;
  `I2c0::recover_bus` and `I2c0::release` are available.
- Updated the SSD1306 example and README for the new API, and added `async`
  keyword/category metadata.

## Ecosystem rename - 2026-12-09

### Changed

- Renamed the ecosystem package and Rust library prefix from `hazard3-*` / `hazard3_*` to `hasard-*` / `hasard_*` for `hasard-bl61x-hal`. Package versions are unchanged.
## 0.3.0
- Update to `hasard-bl61x-pac` 0.3.0: complete DMA and IR, `bl618` gating for
  EMAC/AUADC/AUDAC, checked memory map and register-level access.
- Document the PAC 0.3.0 changes and the remaining CLIC runtime limitation in
  the README.

## 0.1.0
- Initial HAL foundation for Bouffalo Lab BL616 and BL618.
- Re-exports the PAC and runtime entry point, with chip and critical-section features.
- Adds optional `hasard-time` and `hasard-executor` integrations.
- Peripheral drivers and the BL61x time driver are not implemented yet.

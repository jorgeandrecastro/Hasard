# Changelog

## 0.7.1 - 2026-12-14

### Fixed

- Preserve the I2C interrupt *enable* bits (24:29) in `reset`,
  `arm_interrupts` and the handler mask path by using
  read-modify-write instead of full-register writes. Full writes
  cleared the enables, so interrupt-driven (`i2c-irq`) transfers
  never fired and an executor parked forever on the first wait;
  polling was unaffected.
- Always claim CLIC interrupts through `mnxti` in dispatch (the
  direct-ID path could leave a line active and re-trap forever).

## 0.7.0 - 2026-12-14

### Added

- Generalize the `interrupt` module behind `i2c-irq` into a small
  table-driven CLIC API: `bind(ExternalInterrupt, handler, Priority)` /
  `unbind(...)` for any CLIC line (handler table, per-line level,
  non-vector mode), with `I2C0` registered through it like any other
  peripheral. This is the foundation for interrupt-driven drivers
  (next: UART, SPI, DMA, WiFi).
- Add the `time-driver` feature with `time_driver::Timer0Driver`: a
  reusable TIMER0 Hasard time driver (1 MHz tick from a 40 MHz XTAL by
  default) whose `schedule_wake` arms a TIMER0 compare through the CLIC
  `bind` API, so sleeping executors park until expiration instead of
  polling `now()`.

## 0.6.0 - 2026-12-14

### Added

- Add the opt-in `i2c-irq` feature: interrupt-driven async `I2C0` waits
  through the BL616 CLIC. The new `interrupt` module provides the
  `riscv-rt` trap setup plus `mnxti` claim dispatch for the
  `I2C0` line (48), initializes the controller on first use, and enables
  machine-external interrupts. The handler only masks the peripheral
  sources, records the event and wakes the task; FIFO work stays in
  poll context. Without the feature, cooperative polling is unchanged.
  `i2c-irq` requires a `critical-section` implementation (the PAC
  single-hart one is enabled by the feature) and must not be combined
  with application-defined `_setup_interrupts` /
  `_dispatch_core_interrupt` symbols.

### Validation

- Hardware-validated on a BL616DK board through the `hasard-cli` `bl616` /
  `quirky` template with `i2c-irq` enabled: the SSD1306 rotation
  (Quirky / `Hello Hasard!!` / inverted Quirky, counter refreshed every
  200 ms) runs continuously over interrupt-driven `I2C0` transfers.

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

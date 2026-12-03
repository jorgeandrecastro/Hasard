# Changelog

## 0.1.1

### Added
- Async I2C master (`embedded-hal-async`) for the `I2C0` controller, alongside
  the existing blocking implementation. Both run on top of a single shared
  state machine.
- `i2c-irq` feature: interrupt-driven async I2C (`I2C_EXT0`) with a
  waker-based future and no busy-waiting. Without it, async falls back to
  cooperative polling.
- Full `transaction` support: adjacent operations of the same direction are
  merged, a direction change produces a repeated START, and a single STOP ends
  the transaction.
- Automatic splitting of transfers larger than the 32-byte hardware FIFO.
- NACK, arbitration-loss and hardware bus timeout detection.
- `I2c0::with_timeout_polls` to tune the polling timeout.
- Examples: SSD1306 OLED, and a shared-bus SSD1306 + BMP280 example.
- README sections for I2C and the examples.

### Changed
- I2C bus timing is now computed like the ESP-IDF driver, with a clock
  divider, so the full 1 kHz to 400 kHz range is valid.
- `I2c0::new` returns `Error::InvalidArgument` for invalid pins or frequency
  instead of panicking.

### Fixed
- I2C start-up: a START condition is now generated and completion is detected
  from the correct interrupt (`trans_complete` after STOP, `end_detect` after
  END), which fixes the initial timeout.
- GPIO matrix routing for I2C now uses the correct I2CEXT0 signals (53 and 54)
  for both input and output.
- Bus timing and clock configuration are now latched (`conf_upgate`).
- Reads now ACK every byte except the last, which is NACKed.
- I2C no longer stays stuck in NACK after an error: the controller is fully
  reset and reconfigured after any failed or cancelled transaction.

## 0.1.0

- Initial ESP32-C3 HAL scaffold.
- Uses the official `esp32c3` PAC directly.
- Added CPU, GPIO and blocking I2C support.
- Added optional Hazard3 critical-section, time, SYSTIMER time-driver and
  RISC-V thread-executor integration.
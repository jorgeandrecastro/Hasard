# Changelog

## V0.1.0

### Added
- General-purpose I2C master driver for the `I2C0` controller:
  - implements both `embedded-hal-async` (non-blocking) and `embedded-hal`
    (blocking) `I2c` traits on top of a single shared state machine;
  - full `transaction` support with merged operations, repeated START and a
    single final STOP;
  - automatic splitting of transfers larger than the 32-byte hardware FIFO;
  - NACK, arbitration-loss and hardware bus timeout detection.
- `i2c-irq` feature: interrupt-driven async I2C (`I2C_EXT0`) with a
  waker-based future, no busy-waiting. Without it, async falls back to
  cooperative polling.
- SSD1306 OLED example (`ssd1306`) using `hazard3-ssd1306`, the async I2C
  driver, the Hazard3 executor and the SYSTIMER time driver.
- README sections for I2C and the SSD1306 example.

### Fixed
- I2C no longer stays stuck in NACK after an error: the controller is fully
  reset and reconfigured after any failed or cancelled transaction.

## Unreleased

- Initial ESP32-C3 HAL scaffold.
- Uses the official `esp32c3` PAC directly.
- Added CPU, GPIO and blocking I2C support.
- Added optional Hazard3 critical-section, time, SYSTIMER time-driver and
  RISC-V thread-executor integration.
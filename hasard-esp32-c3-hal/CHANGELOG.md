# Changelog

## [0.26.0] - 2026-12-30

### Changed

- **Breaking:** completed the migration to the `hasard-esp32-c3-pac` 0.1.0
  register API in the SYSTIMER time driver and the ADC1/I2C interrupt paths.
  The HAL now uses the PAC's register-specific fields and accessors:
  `timer_unit0_update`, `timer_unit0_value_valid`, `unit0_value_lo`/`hi`,
  `target0_hi`/`lo`, `comp0_load`, `target0_conf`, `target0_int_ena`/`clr`,
  `int_status`, and `apb_saradc1_done_int_ena`/`st`/`clr`. W1C interrupt
  acknowledges use `set_bit()`.
- This restores compilation of the ESP32-C3 time driver, ADC-IRQ and I2C-IRQ
  paths against the generated PAC; all `esp32-c3` CLI templates build again.

## [0.25.0] - 2026-12-30

### Changed

- Switched PAC dependency to local `hasard-esp32-c3-pac` (generated from Espressif SVD) for Hasard ecosystem integration; `unstable-pac` now exports `hasard_esp32_c3_pac`.
- I2C: rebuilt COMD register encoding manually for the generated PAC field layout (compile-checked).

## [0.24.0] - 2026-12-27

### Added

- eFuse read-only helpers (MAC, key purposes, secure-boot flag) in `efuse` module. Hardware-validated on ESP32-C3.
- WDT (MWDT) TIMG0/TIMG1 disable/enable/feed in `wdt` module. Hardware-validated on ESP32-C3.
- SYSTIMER UNIT0/UNIT1 counter read in `systimer` module. Hardware-validated on ESP32-C3.

### Changed

- AES CCM: removed unused-assignment warnings.

## [0.23.0] - 2026-12-26

### Added

- HMAC peripheral (upstream, HMAC-SHA256, eFuse key block) in `hmac` module.
  Hardware-validated on ESP32-C3 (BLOCK_KEY4 / HMAC_UP).

## [0.22.0] - 2026-12-26

### Added

- RSA modular exponentiation accelerator (`rsa` module, 32-bit operand steps).
  Hardware-validated on ESP32-C3.

## [0.21.0] - 2026-12-26

### Added

- HMAC-SHA1/224/256 (over HW SHA) + `hasard-crypto` HMAC drivers.
  Hardware-validated on ESP32-C3 (RFC 4231).

## [0.20.0] - 2026-12-26

### Added

- AES-128/256 CMAC (AES HW) + `hasard-crypto` CMAC drivers. Hardware-validated
  on ESP32-C3 (NIST SP 800-38B).

## [0.19.0] - 2026-12-26

### Added

- AES-128/256 CCM (AES HW + software CBC-MAC) + `hasard-crypto` CCM drivers.
  Hardware-validated on ESP32-C3 (RFC 3610 vector).

## [0.18.0] - 2026-12-26

### Added

- AES-128/256 GCM (AES HW + software GHASH) + `hasard-crypto` GCM drivers.
  Hardware-validated on ESP32-C3 (NIST SP 800-38D vectors).

## [0.17.0] - 2026-12-26

### Added

- AES-128/256 CBC and CTR modes (HAL) + `hasard-crypto` CBC/CTR drivers.
  Hardware-validated on ESP32-C3 (NIST SP 800-38A vectors).

## [0.16.0] - 2026-12-26

### Added

- AES accelerator (AES-128/256 ECB) in `aes` module.
- `crypto` feature: `hasard-crypto` AES-128/256 ECB drivers. Hardware-validated
  on ESP32-C3 (NIST vectors).

## [0.15.0] - 2026-12-26

### Added

- `crypto` feature: `hasard-crypto` RNG driver (hardware). Hardware-validated
  on ESP32-C3.

## [0.14.0] - 2026-12-26

### Added

- SHA-1 and SHA-224 (streaming/multi-block) alongside SHA-256.
- `crypto` feature: `hasard-crypto` SHA-1/SHA-224/SHA-256 drivers. Hardware-
  validated on ESP32-C3 (NIST vectors).

## [0.13.0] - 2026-12-26

### Added

- `crypto` feature: `hasard-crypto` SHA-256 driver (streaming, context holds
  state only). Hardware-validated on ESP32-C3.

## [0.12.0] - 2026-12-25

### Added

- SHA-256 streaming/multi-block (`Sha256` `new/update/finish` + one-shot
  `sha256`). Hardware-validated on ESP32-C3 (NIST `"abc"`, 56-byte 2-block
  vector, streaming split).

## [0.11.0] - 2026-12-25

### Added

- SHA-256 hardware accelerator (`sha` module, one-block, input <= 55 bytes).
  `sha256` example. Hardware-validated on ESP32-C3 (NIST "abc" vector).

## [0.10.0] - 2026-12-25

### Added

- General-purpose timer driver in the `timer` module (TIMG0/TIMG1, 54-bit
  counter, APB 80 MHz). `timer` example. Hardware-validated on ESP32-C3.

## [0.9.0] - 2026-12-25

### Added

- Hardware RNG driver in the `rng` module (`random`, `read`). `rng` example.
  Hardware-validated on ESP32-C3.

## [0.8.0] - 2026-12-25

### Added

- Internal temperature sensor driver in the `tsens` module (`read_raw`,
  `read_celsius`, uncalibrated estimate). `temp_sensor` example.
  Hardware-validated on ESP32-C3.

## [0.7.0] - 2026-12-25

### Added

- GPIO input driver (`gpio::Input`) with async edge/level waits
  (`wait_for_rising_edge`/`falling_edge`/`any_edge`/`high`/`low`) behind the
  `gpio-irq` feature (`GPIO` interrupt). `gpio_irq_button` example (BOOT
  button, GPIO9). Hardware-validated on ESP32-C3.

## [0.6.0] - 2026-12-25

### Added

- LEDC PWM driver in the `ledc` module (6 low-speed channels, 4 timers, APB
  80 MHz, GPIO-matrix output on any pin, 1-14 bit duty). `pwm_led` example
  (fade on GPIO8). Hardware-validated on ESP32-C3.

## [0.5.0] - 2026-12-25

### Added

- ADC1 one-shot driver in the `adc` module: blocking and async reads on
  GPIO0-GPIO5 (raw 12-bit and nominal millivolts, uncalibrated), four
  attenuations, single-instance guard, and an `adc-irq` feature for
  interrupt-driven async reads on `APB_ADC`. `adc1` example (potentiometer on
  GPIO0). Hardware-validated on ESP32-C3 (blocking and async IRQ reads sweep
  the full range).
- `spi-irq` feature: interrupt-driven async SPI2 transfers on the
  `SPI_TRANS_DONE` interrupt (`Interrupt::SPI2`), mirroring `i2c-irq` and
  `uart-irq`. Without it the async driver keeps polling cooperatively with a
  spin budget; with it there is no poll budget (race against your own timeout
  if needed). The `spi-irq` path is build-checked and the `spi_loopback`
  example (blocking traits, with `spi-irq` enabled) passes all modes/frequencies
  on hardware; the async `spi-irq` wake path is hardware-validated by the
  `spi_loopback_async` example.

### Changed

- Require `hasard-executor` 0.6.0 (additive: new `platform-riscv32-n307`
  platform; the generic RISC-V platform behaviour is unchanged).

## 0.4.2

### Changed

- Add a `hasard-cli` quickstart to the README.

## 0.4.1

### Changed

- Require `hasard-executor` 0.5.0 (the `platform-riscv32` behavior is
  unchanged; the generic RISC-V platform just moved to a new minor
  version).

## Ecosystem rename - 2026-12-09

### Changed

- Renamed the ecosystem package and Rust library prefix from `hazard3-*` / `hazard3_*` to `hasard-*` / `hasard_*` for `hasard-esp32-c3-hal`. Package versions are unchanged.
All notable changes to `hasard-esp32-c3-hal` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/). While
the crate is below 1.0, a minor version may contain breaking changes.

## [0.4.0] - 2026-12-08

### Added

- SPI2 master driver in the `spi` module, with blocking and async
  `embedded-hal` implementations.
- `Spi2::new_tx_only` for write-only displays and other TX-only peripherals.
- `Spi2::set_config` for changing frequency and mode at runtime.
- `Error::InUse` for duplicate SPI2 instances and `Error::RxDisabled` for
  reads on TX-only buses.
- Automatic 64-byte FIFO chunking, pin and flash-pin validation, and `Drop`
  cleanup of GPIO routing and peripheral clock.
- Hardware `spi_loopback` example covering modes 0 to 3, 1 to 40 MHz,
  1-to-200-byte transfers, TX-only operation and instance guarding.
- TX-only GC9A01 display example at 10 MHz.

### Changed

- GC9A01 examples now use `Spi2::new_tx_only`; no MISO GPIO is reserved.
- `MS_DLEN` is synchronized only when the transfer length changes.

### Notes

- Hardware validation passed in all combinations of SPI modes 0, 1, 2 and 3
  at 1, 4, 10, 20 and 40 MHz.
- TX-only reads are rejected and TX-only writes plus `flush` pass.

## [0.3.3] - 2026-12-07

### Changed

- Update `hasard-executor` to 0.4.2, `hasard-time` to 0.5.2, and `hasard-time-queue-utils` to 0.3.3.

## [0.3.2] - 2026-12-06

### Changed

- Update `hasard-executor` to 0.4.1, `hasard-time` to 0.5.1, and `hasard-time-queue-utils` to 0.3.2.

## [0.3.1] - 2026-12-05

Hardware validation of the UART1 driver and LD2410C example on ESP32-C3.

### Added

- Hardware loopback test binary (`uart_loopback`) bridging GPIO4 (TX) and GPIO5
  (RX) with and without `uart-irq` enabled.

### Notes

- Validated on hardware (ESP32-C3 Super Mini, GPIO4 <-> GPIO5 loopback):
  TX + flush, concurrent read/write larger than 128 bytes,
  `read_with_timeout`, and `Overrun` error reporting, with and without
  `uart-irq`.
- Validated on hardware: continuous async reception and OLED rendering with
  the `ld2410c` example at 256 000 baud.
- Not yet validated on hardware: blocking and `nb` traits, parity/framing
  error reporting with an external peer.


## [0.3.0] - 2026-12-04

This release adds a UART driver.

### Added

- **UART driver** (`uart` module, `UART1`): `Uart1`, splittable into `Uart1Tx`
  and `Uart1Rx`.
- Blocking (`embedded-io`), async (`embedded-io-async`) and non-blocking
  (`embedded-hal-nb`) trait implementations.
- Reads of unknown length, completed by the RX idle timeout, the FIFO threshold
  or a full buffer. Cancelling a read loses no data.
- `Uart1Rx::read_with_timeout` with any
  `embedded_hal_async::delay::DelayNs` timer.
- Typed errors: `Framing`, `Parity`, `Overrun`, `Break`, `Timeout` and
  `InvalidArgument`.
- Chained `Config`: baud rate, data bits, parity, stop bits, RX FIFO threshold
  and RX idle timeout.
- `uart-irq` feature: interrupt-driven async transfers.
- `irq` feature, shared by `i2c-irq` and `uart-irq`.
- Pure baud rate computation (`uart_baud.rs`) with host tests.
- LD2410C radar + SSD1306 example.

### Changed

- The `interrupt` module is now enabled by `irq` (and therefore by `i2c-irq` or
  `uart-irq`) instead of `i2c-irq` only.
- New dependencies: `embedded-io`, `embedded-io-async` and `embedded-hal-nb`.

### Notes

- Validated on hardware: async reception from an LD2410C at 256 000 baud (8N1).
- Not yet validated on hardware: transmission, blocking and `nb` traits,
  parity, error reporting, `read_with_timeout`.


## [0.2.0] - 2026-12-04

This release hardens the I2C master driver (bus recovery, software timeout,
NACK source) and makes it easier to use (shared bus, extensible configuration).
It contains two breaking changes, described under **Changed** with their
migration.

### Added

- **I2C bus recovery.** If a slave holds SDA low (glitch, aborted transfer, MCU
  reset in the middle of a byte), the driver now generates up to 9 SCL pulses
  followed by a STOP before reconfiguring the controller. It runs once in
  `I2c0::new` and on every error recovery, and costs a single pin read when the
  bus is healthy.
- `I2c0::recover_bus()` to force a bus clear and controller reset. It returns
  `Error::Bus` if SDA is still low afterwards.
- **Software async timeout.** `I2c0::with_async_timeout(delay, timeout_ms)`
  returns a `TimedI2c` that races every async transaction against any
  `embedded_hal_async::delay::DelayNs` timer. It catches what the hardware bus
  timeout cannot (for example an interrupt that never fires). On timeout the
  pending transaction is dropped, the bus is recovered and `Error::Timeout` is
  returned.
- **NACK source.** A NACK is now reported as `NoAcknowledgeSource::Address`
  (no device at that address) or `NoAcknowledgeSource::Data` (a data byte was
  refused) instead of `Unknown`, so scans and drivers can tell "device absent"
  from "byte refused". The controller does not report it, so the driver makes
  it exact by construction: every START sends the address byte in a hardware
  run of its own, and only then the data. A NACK in the address run is an
  address NACK; a NACK in any later run is a data NACK.
- **Shared bus.** `SharedI2c<B>` puts a bus behind an async lock and hands out
  cheap `SharedI2cDevice` handles, each implementing
  `embedded_hal_async::i2c::I2c`. The lock covers a whole transaction, is
  released on cancellation, and wraps either an `I2c0` or a `TimedI2c`.
- **Extensible `Config`.** New settings, with chained builder methods:
  `internal_pullups` (default `true`), `filter_threshold` (0 to 15, 0 disables
  the glitch filter, default 7) and `bus_timeout_exp` (0 to 22, 0 disables the
  hardware bus timeout, default 22). Also `Config::new()` (usable in `const`).
- **`interrupt` module** (with `i2c-irq`): `Priority` (`P1` to `P15`),
  `Interrupt` and `bind()`. Peripheral drivers no longer call
  `esp_hal::interrupt` directly.
- Host-side unit tests for the bus timing computation: exact values at 100 kHz,
  400 kHz and 1 kHz, plus a sweep of every supported frequency checking that
  all values fit their register fields and that the resulting SCL frequency is
  within 2 % of the request.

### Changed

- **Breaking:** `Config` is now `#[non_exhaustive]`, so it can no longer be
  built with a struct literal. This is what allows future settings to be added
  without another breaking change.

  ```rust
  // 0.1
  let cfg = Config { frequency: 400_000 };
  // 0.2
  let cfg = Config::default().frequency(400_000);
  ```

- **Breaking:** `Error::Acknowledge` is replaced by
  `Error::NoAcknowledge(NoAcknowledgeSource)`. The `embedded-hal` error kind is
  now `NoAcknowledge(Address)` or `NoAcknowledge(Data)` instead of
  `NoAcknowledge(Unknown)`.

  ```rust
  // 0.1
  Err(Error::Acknowledge) => { /* ... */ }
  // 0.2
  Err(Error::NoAcknowledge(_)) => { /* any NACK */ }
  Err(Error::NoAcknowledge(NoAcknowledgeSource::Address)) => { /* device absent */ }
  ```

- `critical-section` is now a required dependency of the crate (it was only
  needed with `i2c-irq`), because the shared-bus lock uses it. The application
  must still provide an implementation (see the `critical-section-impl`
  feature).
- `I2c0::new` now rejects out-of-range `Config` values (filter threshold, bus
  timeout exponent) with `Error::InvalidArgument`, in addition to the existing
  pin and frequency checks.
- Every START now sends the address byte in its own hardware run (START +
  address, then an `END` pause) before the data. This costs one extra `END`
  event per START and holds SCL low for a moment, which the I2C protocol
  allows. As a side effect, writes carry up to 32 data bytes per run (31 in the
  first run before).
- The bus timing computation moved to its own pure module so that it can be
  tested on the host. Behaviour is unchanged.

### Notes

- Validated on hardware: bus recovery, software timeout, merged reads,
  writes larger than 31 bytes, data NACK, and address NACK (confirmed
  returning `NoAcknowledge(Address)` on an unused address after moving the
  address byte to its own hardware run).
- The bus-clear pulse timing is spin-loop based and not calibrated (a few
  microseconds per half period at 160 MHz).
- The glitch filter, pull-up and bus timeout settings are applied on every
  controller re-initialisation, so they survive error recovery.


## 0.1.4

### Added
- Validated 400 kHz I2C fast mode operation, writes larger than 31 bytes (64-byte
  write check), and merged consecutive read operations (`Operation::Read`
  chaining) in the shared SSD1306 + BMP280 example.
- Ensured `rustfmt` and `clippy` components are explicitly installed in the
  `lint` job of `.github/workflows/esp32-c3-hal.yml`.

### Fixed
- Formatted the `Operation::Read` match arm in `src/i2c.rs` to satisfy
  `cargo fmt --check`.

## 0.1.3

### Added
- Added GitHub Actions workflow `.github/workflows/esp32-c3-hal.yml` running
  `check` (I2C polling and `i2c-irq` matrix), `minimal` (`esp32c3,rt`),
  `examples` (all example binaries), `lint` (`cargo fmt --check` and
  `cargo clippy -- -D warnings`), and `docs` (`cargo doc` with `-D warnings`),
  scoped to changes under `hasard-esp32-c3-hal/**`, its path dependencies,
  and the workflow file.
- Added a waker-based async bus lock in the BMP280 + OLED example supporting
  up to 4 waiting tasks with a cooperative yield fallback and `Drop` wakeup,
  replacing timer-based polling.
- Added automatic re-initialization (hot-swap / recovery) for both SSD1306 and
  BMP280 after init failures or runtime I2C/read/flush errors.
- Added a `log_bmp_error!` macro in the BMP280 + OLED example to consolidate
  error reporting.

### Fixed
- Fixed broken rustdoc links in `src/i2c.rs` pointing to `embedded_hal::i2c::I2c`
  instead of `embedded_hal_1`.
- Fixed negative temperature display sign handling in the BMP280 + OLED example
  for values between `-0.99 °C` and `0 °C`.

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
- Added optional Hasard critical-section, time, SYSTIMER time-driver and
  RISC-V thread-executor integration.
# Changelog

## 0.26.0

- BL616: `crypto` drivers extended with SHA-512/224, SHA-512/256, HMAC-SHA512/224 and HMAC-SHA512/256 (over SEC_ENG SHA).
  Hardware-validated on BL616DK via `hasard-crypto` traits ("abc" SHA-512/224/512-256, RFC4231 HMAC-SHA384/512-224/512-256).

## 0.25.0

- BL616: `crypto` drivers extended with SHA-384/512 and HMAC-SHA384/512 (over SEC_ENG SHA).
  Hardware-validated on BL616DK via `hasard-crypto` traits ("abc" SHA-384/512, RFC4231 HMAC-SHA512).

## 0.24.0

- BL616: `crypto` drivers extended with HMAC-SHA1/224/256 (over SEC_ENG SHA).
  Hardware-validated on BL616DK via `hasard-crypto` trait (RFC 4231 HMAC-SHA256 vector).

## 0.23.0

- BL616: `crypto` drivers extended with AES-128/256 CTR (stateful, HW AES-ECB counter blocks).
  Hardware-validated on BL616DK via `hasard-crypto` trait (NIST SP800-38A F.5.1 2-block).

## 0.22.0

- BL616: `crypto` drivers extended with AES-128/256 ECB/CBC (in addition to SHA-1/224/256 + AES-128/256-GCM + TRNG).
  Hardware-validated on BL616DK via `hasard-crypto` traits (NIST ECB/CBC vectors).

## 0.21.0

- BL616: `crypto` feature registers SEC_ENG SHA-1/224/256 and AES-128/256-GCM as global `hasard-crypto` drivers.
  Hardware-validated on BL616DK via `hasard-crypto` traits (`Sha256::digest`, `Aes128Gcm`, `rng_fill_bytes`).

## 0.20.0

- BL616: `gcm::{encrypt,decrypt}` AES-GCM (AES-CTR + GMAC/GHASH), 16-byte aligned, 96-bit IV, constant-time tag verify.
  Hardware-validated on BL616DK (NIST GCM case 2: ct+tag OK).

## 0.19.0

- BL616: `gmac::Gmac` (SEC_ENG GMAC link mode) blocking GHASH/GCM multiply primitive, non-cacheable staging.
  Hardware-validated on BL616DK (NIST GHASH H*C and 2-block vectors). AES-256-ECB and AES-128-CTR (2-block) also hardware-validated.

## 0.18.0

- BL616: `sha::Sha` generic SEC_ENG SHA engine (SHA-1/224/256/384/512/512T) + `Sha256` compat wrapper.
  Hardware-validated on BL616DK (SHA-256/SHA-1/SHA-512 "abc" vectors).

## 0.17.0

- BL616: `aes::Aes` (SEC_ENG AES) blocking AES-128/256 ECB/CBC/CTR encrypt/decrypt, with non-cacheable
  staging buffers and busy-timeout. Hardware-validated (AES-128 ECB/CBC NIST vectors).

## 0.16.0

- BL616: `sha::Sha256` (SEC_ENG SHA accelerator) blocking SHA-256 (`digest`/`update`/`finish`), with
  SEC_ENG clock gate and busy-timeout. Uses a non-cacheable staging buffer for SEC_ENG DMA reads.
  Hardware-validated on BL616DK (NIST vectors: empty, "abc", 448-bit long).

## 0.15.0

- BL616: `trng::Trng` (SEC_ENG TRNG) blocking entropy driver (`read_block`/`fill_bytes`/`random_u32`),
  with clock-gate check, busy timeout and `ht_error` handling. Optional `crypto-rng` feature registers
  it as the global `hasard_crypto::driver::Rng` (serialized via critical-section).
- Bump `hasard-executor` dep to 0.6.0 (matches workspace).

## 0.14.1

### Changed

- Update the README dependency examples for this patch release.

## 0.14.0

### Changed

- README/metadata synced: document `hasard-cli` quickstart and full driver list (I2C0/UART0/SPI/SoftSpi/GPIO/PWM/ADC/WDT/DMA).

## 0.13.0

### Fixed

- DMA (BL616): make mem-to-mem transfers actually complete on hardware.
  - enable DMA master/slave clocks (`cgen_m_dma` + `cgen_s1_dma`) and apply DMA reset pulse (`swrst_s1c`);
  - use non-cacheable OCRAM/WRAM alias (`0x22FC...`) and a small CPU bounce for cacheable RAM buffers;
  - set control bit `I` (TC) and poll RAW TC/ERR status (masked status can stay 0) so `wait()` returns success.

### Added

- `dma::Error::Timeout`.

### Breaking

- `DmaChannel::wait()`/`copy_mem()` now return `Error::Timeout` instead of hanging or misreporting a completed transfer as an error.

## 0.12.0

### Added

- `dma::Dma` / `DmaChannel` (DMA0, 4 channels): minimal blocking driver. Raw `configure/start/wait` and `copy_mem` helper (mem-to-mem, byte). Periph request IDs exposed.

## 0.11.0

### Added

- `wdg::Watchdog`: WDT driver (configure/start/stop/feed, reset or interrupt mode).

## 0.10.8

### Added

- `adc::Config` (`Vref`, `Resolution`) and `Adc::with_config`.
- `Adc::read_mv()` (raw to millivolts, no eFuse trim). Sequential multichannel supported by calling `read_raw`/`read_mv` per channel.

## 0.10.7

### Added

- `adc::Adc`: minimal BL616 GPADC one-shot blocking driver (`read_raw` / `read_raw_count`).
- `adc::Channel` with BL616DK GPIO mapping (`from_gpio`, e.g. GPIO12 = CH6).
- `adc::configure_analog_pin` to switch a pad to analog mode (func=10/AE), and GLB GPADC clock enable in `Adc::new`.

## 0.10.6

### Changed

- PWM docs: note BL616DK GPIO17 is reserved by CAM/I2S in the SDK board config; prefer free pads such as GPIO11/GPIO12.
- Fix `set_line_enabled` dead_code warning when building with `_clic` but without `time-driver`.

## 0.10.5

### Added

- `pwm::Pwm` (PWM v2 MC0): configure clock/period, set channel threshold/duty, route
  positive output to any GPIO pad (`GPIO_FUNC_PWM0`) and start/stop. Includes a
  `Config::servo_50hz()` preset (32 kHz / 1, 20 ms frame) for hobby servos.
- `delay::Delay::delay_ms` / `delay_us` convenience helpers.

## 0.10.4

### Added

- GPIO interrupt support: `InterruptMode`, `Input::enable_interrupt`/`disable_interrupt`/
  `clear_interrupt`/`is_interrupt_pending`, and async `Input::wait_for_interrupt` (CLIC
  `GPIO_INT0`) behind the CLIC runtime (`_clic`).

## 0.10.3

### Added

- `gpio::Input` (pull-up/pull-down/none) with `embedded-hal` `InputPin`, and
  `gpio::Pull` configuration. Validated on BL616DK BOOT button (GPIO2).

## 0.10.2

### Changed

- Clarified README (quick start, feature/IRQ table, SPI/GPIO/delay section, time-driver setup) and updated package description.

## 0.10.1

### Changed

- Documented feature selection (quick start with `time-driver`/`i2c-irq`/`executor-thread`)
  and clarified CLIC IRQ behaviour: I2C async waits park on CLIC line 48 with `i2c-irq`;
  UART async waits park on CLIC line 44 when the CLIC runtime is enabled (`i2c-irq` or
  `time-driver`); `time-driver` arms TIMER0 compare wakeups via CLIC.

## 0.10.0

### Added

- `gpio::Output`: software-controlled push-pull GPIO output (any pad 0..=45),
  with `embedded-hal` `OutputPin` and a raw `set_high`/`set_low` API.
- `spi::Spi0`: blocking SPI0 master (mode 0, 8-bit, MSB first) with
  `embedded-hal` `SpiBus` and `embedded-hal-async` `SpiDevice` (polled FIFO,
  clock from XCLK via the SDK divisor formula).
- `spi::SoftSpi`: bit-banged SPI device (mode 0, MSB first) on any GPIO pads,
  implementing `embedded-hal-async` `SpiDevice` for display drivers that need
  the async trait.
- `delay::Delay`: blocking `DelayNs` backed by the free-running TIMER0 counter
  (1 µs ticks).

## 0.9.0

### Added

- `uart` driver for `UART0` (GPIO21 TX / GPIO22 RX on the BL616DK):
  blocking `write`/`flush`/`read`, plus async `write_async`/`read_async`
  that use cooperative polling, or park on the UART0 CLIC line (44) when
  the CLIC runtime is enabled. Configured from XCLK at 8N1 with the SDK
  baud-divisor formula. Hardware-validated with an LD2410C radar.

### Changed

- The CLIC runtime moved behind the internal `_clic` feature (enabled by
  `i2c-irq` and `time-driver`), so the UART and TIMER0 waits can use it
  without requiring `i2c-irq`.

## 0.8.1

### Fixed

- Re-arm a short TIMER0 backup (10 ms) in the compare handler after
  every wake instead of leaving the compare disarmed. A wake landing
  between the executor's signal check and `wfi` could otherwise sleep
  forever with no pending interrupt left to wake the core. Verified
  on hardware: the OLED template runs with the backup armed.

## 0.8.0

### Changed

- The `executor-thread` feature now selects `hasard-executor`'s new
  `platform-riscv32-e907` platform (requires `hasard-executor` 0.5.0)
  instead of the generic `platform-riscv32`. On E907, `wfi` with global
  interrupts disabled does not wake for pending CLIC interrupts
  (verified on BL616 hardware), so the generic section-guarded idle
  lost interrupt wakes; the E907 idle sleeps with interrupts enabled.
  This pairs with the `time-driver` feature, whose TIMER0 compare
  wakeups interrupt the sleep.
- `time-driver` no longer implies `i2c-irq`; both now enable the
  internal CLIC runtime. I2C waits use the interrupt when `i2c-irq` is
  on, cooperative polling otherwise.
- Core initialisation now mirrors the SDK (`start.S`/`system_bl616.c`):
  `mtvec` in CLIC mode (3) pointing at the crate's own 64-byte aligned
  trap entry with an `MTVT` vector table, `MXSTATUS` (THEADISAEE, MM),
  `MEXSTATUS` (no push/pop) and `mstatus.FS` (Initial).
- `I2c0::new` binds the I2C0 CLIC line only after the controller is
  initialised with all its interrupt sources masked.
- `schedule_wake` uses TIMER0 compare 0 (CLIC line 52) instead of the
  CORET systimer compare, which on BL616 traps through CLIC line 7 in a
  way that never returns to the main context (verified on hardware).
  `MTIME` is at compare-base + 0x7FF8 (ACLINT layout), not the SDK
  header's 0x7FF4.

### Fixed

- I2C0 interrupt register handling no longer clobbers latched state.
  State bits (0:5) are write-1-to-clear: the previous read-modify-write
  in the handler and in `arm_interrupts` wrote the latched 1s back and
  cleared a just-raised transfer-end state before the parked task could
  poll it, so interrupt-driven (`i2c-irq`) transfers never completed
  (verified on BL616 hardware). Handler, `reset` and `arm_interrupts`
  now use full-register writes with a precise value: state and clear
  bits written 0, per-source enable bits (24:29) preserved, mask bits
  set/unmasked as intended.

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

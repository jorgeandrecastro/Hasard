# Changelog

## 0.133.1 - 2027-01-02

### Fixed

- Reverted `bk7238/async-noatomic` template to the HW-validated `spawn()` form (fixes CI build error from opaque future typing).

## 0.133.0 - 2027-01-02

### Fixed

- `bk7238/async-noatomic` template uses `hasard-executor-noatomic 0.3.1` `spawn!` macro with explicit future type (fixes opaque-future static inference).

## 0.132.0 - 2027-01-02

### Changed

- `bk7238/async-noatomic` template uses `hasard-executor-noatomic 0.3.0` and `spawn!` macro.

## 0.131.0 - 2027-01-02

### Changed

- `bk7238/async-noatomic` template bumped to `hasard-executor-noatomic 0.2.0` and uses `spawn()` API.
- Docs updated for BK7238 async-noatomic validation/status.

## 0.130.0 - 2027-01-02

### Added

- `bk7238/async-noatomic` template: 2-task async demo on BK7238 using
  `hasard-executor-noatomic` (`Timer::after()` wakes) with SSD1306 Quirky/counter
  over I2C2 and PWM fade on P7 (external LED), UART2 logs.

## 0.129.0 - 2027-01-02

### Changed

- Bumped Pico 2 W templates to `hasard-cyw43-pio 0.11.0` (aligned with `hasard-rp 0.15.4`).

## 0.128.0 - 2027-01-01

### Added

- `bk7238/pwm-oled` template: PWM fade demo on P7/P8/P9 (external LED) with
  SSD1306 status and UART2 logs; mapping validated on XH-WB3S (P7 PWM1 `f0 G0C1
  m1`, P8 PWM2 `f0 G1C0 m1`, P9 PWM3 `f0 G1C1 m1`).

### Changed

- BK7238 templates/docs bumped to `hasard-bk7238-hal 0.5.0`; help/tests updated
  for the `pwm-oled` example.

## 0.127.0 - 2027-01-01

### Added

- `bk7238/async-tick` template: `hasard_time::Timer::after(500ms)` (real
  `schedule_wake` TIMER2 one-shot) plus TIMER1 1 Hz IRQ counter on SSD1306 OLED,
  LED P6 and UART2 logs; hardware-validated on NiceMCU XH-WB3S.

### Changed

- BK7238 help/tests updated for the `async-tick` example.

## 0.126.0 - 2027-01-01

### Changed

- Bumped BK7238 templates (`quirky`, `irq-tick`) to `hasard-bk7238-hal 0.4.0`.
- `bk7238/irq-tick` template migrated to the shared TIMER IRQ dispatcher API
  (`timer::start_periodic`); validated on NiceMCU XH-WB3S.

## 0.125.0 - 2027-01-01

### Added

- BK7238 `irq-tick` template and CLI example: TIMER1 1 Hz interrupt
  (`IRQ_TIMER = 8`), SSD1306 OLED showing `hb` (500 ms heartbeat) and `tk`
  (IRQ ticks), LED P6 toggle, UART2 logs and watchdog feed. Hardware-validated
  on NiceMCU XH-WB3S.
- CLI help, README documentation and generator regression coverage for the
  `bk7238` / `irq-tick` combination.

### Changed

- Bumped BK7238 templates (`quirky`, `irq-tick`) to `hasard-bk7238-hal 0.3.0`
  (bootloader-compatible IRQ handler pointer at `0x0040_0000`, minimal ICU IRQ
  dispatch and W1C TIMER1 interrupt clearing).

## 0.124.11 - 2026-12-31

### Changed

- Bumped Pico 2 / Pico 2 W templates to `hasard-rp 0.15.4`.


## 0.124.10 - 2026-12-31

### Changed

- Bumped Pico 2 / Pico 2 W templates to `hasard-rp 0.15.3` (dormant request-rejection fix).


## 0.124.9 - 2026-12-31

### Changed

- Bumped Pico 2 W templates to `hasard-rp 0.15.2`.

### Removed

- Pico 2 `rfid-rc522` template (removed after unsuccessful hardware bring-up).



## 0.124.8 - 2026-12-30

### Added

- Pico 2 `pio-uart` template (general PIO0 UART 115200, GP0 TX / GP1 RX, loopback test with SSD1306 status).

### Changed

- Bumped Pico 2 templates to `hasard-rp 0.15.2`.

## 0.124.7 - 2026-12-30

### Added

- Pico 2 `deep-sleep-resume` template (POC): reboot-on-wake dormant flow that
  keeps a counter in POWMAN scratch (`SCRATCH0`).

### Changed

- Bumped Pico 2 templates to `hasard-rp 0.15.1`.

## 0.124.6 - 2026-12-30

### Added

- Pico 2 `deep-sleep-alarm` template (AON timer dormant wake only, no GPIO wake).

### Fixed

- Pico 2 deep-sleep templates: visible LED boot/wake blink timing.

## 0.124.5 - 2026-12-30

### Changed

- `pico2/deep-sleep` template: use `hasard-rp 0.15.0` + opt-in feature `dormant`,
  decode raw POWMAN wake source, and wait for GPIO14 release before arming
  level-low dormant wake (avoids pending-wake block). Still experimental
  (not power-measured).

## 0.124.4 - 2026-12-30

### Added

- Pico 2 `deep-sleep` template (`hasard-cli new ... --chip pico2 --example deep-sleep`) for RP2350 POWMAN dormant smoke test (AON timer wake, reboot-on-wake).

### Changed

- Bumped Pico 2 templates to `hasard-rp 0.14.3`.

## 0.124.3 - 2026-12-30

### Fixed

- `pico2/low-power-idle` template now uses `hasard_rp::executor::Executor`
  (RP thread executor) so the `low-power-idle` feature is actually exercised.

### Added

- Pico 2 `multicore-low-power` template (two thread executors, core0 LED + core1 SSD1306 counters) for `hasard-rp` `low-power-idle` multicore smoke testing.

### Changed

- Updated `pico2` low-power-idle template (LED + SSD1306 + same-core `Signal` wake validation).
- Bumped Pico 2/Pico 2 W templates to `hasard-rp 0.14.2`.

## 0.124.1 - 2026-12-30

### Fixed

- Bumped Pico 2 W templates to `hasard-cyw43-pio 0.10.2` (aligned with `hasard-rp 0.14.0`) to avoid resolving two incompatible `hasard-rp` versions.

## 0.124.0 - 2026-12-30

### Added

- Pico 2 `low-power-idle` template (`hasard-cli new ... --chip pico2 --example low-power-idle`) to validate the `hasard-rp` `low-power-idle` feature (WFI thread-idle) with a 1 s LED heartbeat.

### Changed

- Bumped Pico 2/Pico 2 W templates to `hasard-rp 0.14.0`.
- Bumped Pico 2 W templates to `hasard-cyw43-pio 0.10.2`.

### Notes

- `low-power-idle` template is a LED-only smoke test (no OLED/current measurement).

## 0.123.4 - 2026-12-30

### Documentation

- Harmonized RP2350 RISC-V branding to Hasard in the RTOS template README
  and changelog. Updated generated RTOS templates to request
  `hasard-rtos` 0.4.2.

## 0.123.3 - 2026-12-30

### Fixed

- Corrected documentation for the BK7238 PAC/HAL package pair:
  `hasard-bk7238-pac` 0.1.0 and `hasard-bk7238-hal` 0.2.1.

## 0.123.2

### Fixed

- Fixed Pico 2 `hmac-sha256` template: corrected RFC 4231 case 2 expected prefix
  (test vector constant), so the OLED now reports `c2 OK`.
- Corrected documentation for the BK7238 companion PAC: it is
  `hasard-bk7238-pac` 0.1.0 with `hasard-bk7238-hal` 0.2.0.

## 0.123.1

### Fixed

- Fixed Pico 2 `rng` and `hmac-sha256` templates: use the standard RP2350
  RISC-V `.cargo/config.toml` (`-Tembassy_rp_irq.x`, no `device.x`/`defmt.x`),
  matching the other `pico2` templates.

## 0.123.0

### Changed

- All `pico2` templates now require `hasard-rp` 0.13.3.
- Added Pico 2 `rng` and `hmac-sha256` templates (TRNG/HMAC-SHA256 hardware
  crypto over `hasard-crypto`).
- `pico2/otp-crypto` now uses the strengthened `hasard-rp` OTP lock helpers.

## 0.122.0

### Changed

- All `esp32-c3` templates now require `hasard-esp32-c3-hal` 0.26.0. That
  release completes the breaking `hasard-esp32-c3-pac` 0.1.0 register API
  migration for the SYSTIMER time driver, ADC1 interrupts and I2C interrupts;
  generated `esp32-c3` projects compile again, including interrupt-driven
  `adc1`, `i2c-irq` (`ssd1306`, `quirky`, `ld2410c`) and time-driver examples.
- Extended template regression coverage to every supported chip: `pico2`,
  `pico2-w`, `ch32v203c8t6`, `bl616`, `gd32vw553`, `esp32-c3` and `bk7238`.

## 0.121.0

### Changed

- `pico2/otp-crypto`: added a prominent **irreversible OTP operation** warning
  to the generated README and CLI docs. The first boot permanently provisions
  and locks OTP page 3 with no erase, recovery, or factory-reset path; use a
  dedicated Pico 2 board for this demo.

## 0.120.2

### Changed

- `pico2/otp-crypto` hardware-validated on a Pico 2 (RP2350): first boot
  provisions and locks OTP page 3 (`KEY PROVISIONED`, `PAGE3 LOCK OK`), and a
  reset without BOOTSEL reloads the key (`KEY LOADED`, same fingerprint,
  `dec OK msg OK`, `SECRET OK!`). Documented the validation in the template
  and CLI docs.

## 0.120.1

### Changed

- Translated the generated Pico 2 `README.md` template to English.
- Added GitHub Actions regression workflows for `hasard-cli`/Pico 2 templates,
  `hasard-rp`, and documentation English checks.

## 0.120.0

### Added

- `pico2/otp-crypto` template now provisions a random 16-byte key into OTP page 3
  on first boot, verifies it, and permanently locks the page (secure read-only,
  non-secure and bootloader inaccessible) through the `0xF87` page-lock row.
- The template applies the same restriction immediately with `SW_LOCK` and
  displays `KEY PROVISIONED` / `KEY LOADED`, `PAGE3 LOCK OK`, a short key
  fingerprint, and the decrypt status. The key itself is never displayed.
- `pico2/otp-crypto` enables the `hasard-rp` `unstable-pac` feature for `SW_LOCK`.

### Changed

- Harmonized `pico2` and `pico2-w` templates on `hasard-rp 0.13.2`.
- Translated all template READMEs and the CLI documentation to English.

### Fixed

- OTP page 3 is no longer overwritten if it already contains data; the template
  reports `OTP KEY ERR` and leaves the OTP untouched.

## 0.119.0

### Changed

- Harmonized `pico2-w` templates (`quirky`, `quirky-pio`) on `hasard-rp 0.13.1`
  and `hasard-cyw43-pio 0.10.1`.

## 0.118.0

### Fixed

- `pico2/otp-crypto` template: `kdf_in` was 24 bytes while `kdf_in[8..]` is
  16 bytes and the suffix `b"hasard-otp-v1"` is 13 bytes. `copy_from_slice`
  panicked at runtime, halting the CPU right after `UID OK` (LED stopped, OLED
  stayed on `UID OK`). `kdf_in` is now 21 bytes (8-byte UID + 13-byte suffix).
- `pico2/otp-crypto` template: AES-128-GCM AAD must be a multiple of 16 bytes;
  `b"demo"` (4 bytes) made `encrypt().unwrap()` panic. Uses empty AAD and
  reports errors instead of unwrapping.
- `pico2` `crypto` / `otp-crypto` generated projects now receive their own
  `flash.sh` (previously fell back to the `quirky` script with the wrong binary
  name). Both templates are wired through `hasard-cli new`.

### Changed

- Harmonized all `pico2` templates on `hasard-rp 0.13.1`.
- `pico2/otp-crypto` derives its key via the HAL `hasard_rp::sha256::Sha256`
  driver.
- Documented the `otp-crypto` panic pitfalls and the SHA-256/reset rule in the
  template README and the CLI README.

## 0.117.0

### Added

- `pico2` `otp-crypto` template: key derived from the OTP UID (SHA-256 HW) + AES-128-GCM (SW) for secrets at rest, SSD1306 demo.

## 0.116.0

### Added

- `pico2/crypto` also validates HMAC-SHA-256 (RP2350 SHA-256 HW) via `hasard-crypto`.

### Changed

- Bumped pico2 crypto templates to `hasard-rp 0.13.0` (`crypto-hmac-sha256`).

## 0.115.0

### Added

- `pico2/crypto` also validates HMAC-SHA-256 (RP2350 SHA-256 HW) via `hasard-crypto`.

### Fixed

- `pico2/crypto` template: register AES-128-GCM RustCrypto driver (`use hasard_crypto_rustcrypto as _`).

## 0.114.0

### Added

- `pico2` `crypto` template: `hasard-crypto` demo (RP2350 SHA-256 HW + TRNG HW + AES-128-GCM SW via RustCrypto) + SSD1306. HW-validated.

### Changed

- Bumped pico2 crypto templates to `hasard-rp 0.11.0`.
- Aligned all generated project templates with the new minor-release versions of
  the Hasard HALs, RTOS and radio crates.

## 0.112.0

### Added

- `pico2` `sha256` template: RP2350 SHA-256 HW accelerator demo + SSD1306 (I2C0 GP4/GP5), NIST vectors. HW-validated.
- `pico2` `trng` template: RP2350 TRNG demo + SSD1306. HW-validated.

## 0.111.0

### Added

- `pico2` `rtos-hasard-smoke` template: native `hasard-rtos` (RP2350 Hasard SIO MTIME/MTIMECMP tick, no SDK/FreeRTOS) + 2 tasks + mutex counter + GPIO25 LED blink. HW-validated on Pico 2 (Hasard RISC-V). Includes `flash.sh` (`picotool` UF2).

### Changed

- Bumped RTOS smoke templates to `hasard-rtos 0.3.0` (adds RP2350 Hasard port).

## 0.110.0

### Added

- `esp32-c3` `rtos-hasard-smoke` template: native `hasard-rtos` (SYSTIMER tick, no SDK/FreeRTOS) + 2 tasks + mutex counter + `now_ms/ticks` logs + GPIO8 LED blink. HW-validated on ESP32-C3.
- `gd32vw553` `rtos-hasard-smoke` template: native `hasard-rtos` (ECLIC + SysTimer MTIMER tick, no SDK/FreeRTOS) + 2 tasks + mutex counter + UART logs + PC13 LED blink. HW-validated on GD32VW553.

### Changed

- Bumped RTOS smoke templates to `hasard-rtos 0.2.0` (multi-port: BL61x/ESP32-C3/GD32VW55x).

## 0.109.0

### Added

- `bl616` `rtos-executor` template: `hasard-executor` (raw) running inside a `hasard-rtos` task (custom pender -> `task_notify`, poll/wait loop) + async `Timer` task + OLED/LED. HW-validated on BL616DK.

### Changed

- BL616 native-RTOS templates bumped to `hasard-rtos 0.1.1` (exports `current_task_id/task_notify/task_wait_notification` for executor integration).

## 0.108.0

### Added

- `bl616` `rtos-async-timer` template: native `hasard-rtos` + `hasard-time::Timer::after_millis().await` (tick-hz-100, wakes drained on RTOS tick) polled in an RTOS task + OLED/LED. HW-validated on BL616DK (async/timer counters moving, heartbeat + LED blink).

### Changed

- BL616 native-RTOS templates bumped to `hasard-rtos 0.1.0`.

## 0.107.0

### Added

- `bl616` `rtos-sync-crypto` template: native `hasard-rtos` + `hasard-sync::Signal` + `Mutex` + SEC_ENG TRNG/SHA-256 under scheduler + OLED/LED. HW-validated on BL616DK (counters moving, heartbeat + LED blink).

## 0.106.0

### Added

- `bl616` `rtos-hasard-smoke` template: native `hasard-rtos` (preemptive, no SDK/FreeRTOS) + HAL I2C/OLED + LED + `hasard-rtos::Mutex` + `now_ms/ticks` (time feature). HW-validated on BL616DK.

### Notes

- WiFi is **not** supported on native `hasard-rtos` yet (requires proprietary RF/PHY/platform init + MAC/WIFI IRQ wiring). Use `sdk-c/sdk-rtos` WiFi path for WiFi.

## 0.105.0

### Changed

- BL616 templates bumped to `hasard-bl61x-hal 0.26.0` (SHA-512/224/256 + HMAC-SHA512/224/256 hasard-crypto drivers).

## 0.104.0

### Changed

- BL616 templates bumped to `hasard-bl61x-hal 0.25.0` (SHA-384/512 + HMAC-SHA384/512 hasard-crypto drivers).

## 0.103.0

### Changed

- BL616 templates bumped to `hasard-bl61x-hal 0.24.0` (HMAC-SHA hasard-crypto drivers).

## 0.102.0

### Changed

- BL616 templates bumped to `hasard-bl61x-hal 0.23.0` (AES-CTR hasard-crypto driver).

## 0.101.0

### Changed

- BL616 templates bumped to `hasard-bl61x-hal 0.22.0` (AES ECB/CBC hasard-crypto drivers).

## 0.100.0

### Added

- `bl616` `crypto` template (hasard-crypto SHA-256 + AES-128-GCM + TRNG on SSD1306). Hardware-validated on BL616DK.

### Changed

- BL616 templates bumped to `hasard-bl61x-hal 0.21.0`.

## 0.99.0

### Changed

- BL616 templates bumped to `hasard-bl61x-hal 0.21.0` (hasard-crypto SHA/GCM drivers).

## 0.98.0

### Changed

- BL616 templates bumped to `hasard-bl61x-hal 0.20.0` (AES-GCM).

## 0.97.0

### Changed

- BL616 templates bumped to `hasard-bl61x-hal 0.19.0` (GMAC/GHASH).

## 0.96.0

### Changed

- BL616 templates bumped to `hasard-bl61x-hal 0.18.0` (generic SHA-1/224/256/384/512).

## 0.95.0

### Added

- `bl616` `aes128` template (SEC_ENG AES-128 ECB/CBC NIST vectors on SSD1306). Hardware-validated on BL616DK.

### Changed

- `bl616` `aes128` template requires `hasard-bl61x-hal 0.17.0`.

## 0.94.0

### Added

- `bk7238` `quirky` template: SSD1306 OLED over I2C2 (P24 SCL / P26 SDA), UART2 logs (P0/P1), LED on P6, TIMER0 1 s refresh with 64-bit microsecond tick, watchdog feed, `./flash.sh` build/packaging/flashing via ltchiptool (`elf2bin xh-wb3s`, app at `0x11000`). Requires `hasard-bk7238-hal 0.1.0` (and `hasard-bk7238-pac 0.1.0`). Hardware-validated on NiceMCU XH-WB3S.

## 0.93.0

### Added

- `bl616` `sha256` template (SEC_ENG SHA-256 NIST vectors on SSD1306). Hardware-validated on BL616DK.

### Changed

- BL616 templates bumped to `hasard-bl61x-hal 0.16.0`.

## 0.92.1

### Fixed

- BL616 `trng` template: bump `hasard-bl61x-hal` to 0.15.0 (needs `crypto-rng`).

## 0.92.0

### Added

- `bl616` `trng` template (SEC_ENG TRNG + `hasard-crypto` RNG backend). Hardware test: build+flash, read over UART.

### Changed

- BL616 templates bumped to `hasard-bl61x-hal 0.15.0`.

## 0.91.0

### Changed

- ESP32-C3 templates bumped to `hasard-esp32-c3-hal 0.24.0` (eFuse read-only, WDT, SYSTIMER).


### Changed

- ESP32-C3 templates bumped to `hasard-esp32-c3-hal 0.23.0` (HMAC peripheral eFuse).


### Changed

- ESP32-C3 templates bumped to `hasard-esp32-c3-hal 0.19.0`.

## 0.88.0

### Changed

- ESP32-C3 templates bumped to `hasard-esp32-c3-hal 0.18.0`.

## 0.87.0

### Changed

- ESP32-C3 templates bumped to `hasard-esp32-c3-hal 0.17.0`.

## 0.86.0

### Changed

- ESP32-C3 templates bumped to `hasard-esp32-c3-hal 0.16.0`.

## 0.85.0

### Changed

- ESP32-C3 templates bumped to `hasard-esp32-c3-hal 0.15.0`.

## 0.84.0

### Changed

- ESP32-C3 templates bumped to `hasard-esp32-c3-hal 0.14.0` (SHA-1/224/256).

## 0.83.0

### Changed

- ESP32-C3 templates bumped to `hasard-esp32-c3-hal 0.13.0`.

## 0.82.0

### Changed

- ESP32-C3 templates bumped to `hasard-esp32-c3-hal 0.12.0` (SHA-256 streaming/multi-block).

## 0.81.0

### Added

- `esp32-c3` `sha256` template (hardware SHA-256). Hardware-validated on ESP32-C3.

### Changed

- ESP32-C3 templates bumped to `hasard-esp32-c3-hal 0.11.0`.

## 0.80.0

### Added

- `esp32-c3` `timer` template (TIMG0 counter). Hardware-validated on ESP32-C3.

### Changed

- ESP32-C3 templates bumped to `hasard-esp32-c3-hal 0.10.0`.

## 0.79.0

### Added

- `esp32-c3` `rng` template (hardware RNG). Hardware-validated on ESP32-C3.

### Changed

- ESP32-C3 templates bumped to `hasard-esp32-c3-hal 0.9.0`.

## 0.78.0

### Added

- `esp32-c3` `temp-sensor` template (internal TSENS temperature).
  Hardware-validated on ESP32-C3.

### Changed

- ESP32-C3 templates bumped to `hasard-esp32-c3-hal 0.8.0`.

## 0.77.0

### Added

- `esp32-c3` `gpio-irq-button` template (async GPIO IRQ on BOOT/GPIO9).
  Hardware-validated on ESP32-C3.

### Changed

- ESP32-C3 templates bumped to `hasard-esp32-c3-hal 0.7.0`.

## 0.76.0

### Added

- `esp32-c3` `pwm-led-fade` template (LEDC PWM fade on GPIO8). Hardware-validated on
  ESP32-C3.

### Changed

- ESP32-C3 templates bumped to `hasard-esp32-c3-hal 0.6.0`.

## 0.75.0

### Added

- `esp32-c3` `adc1` template (ADC1 one-shot on GPIO0, blocking + async IRQ read,
  nominal millivolt estimate). Hardware-validated on ESP32-C3.

### Changed

- ESP32-C3 templates bumped to `hasard-esp32-c3-hal 0.5.0` and
  `hasard-executor 0.6.0`.

## 0.74.0

### Added

- `gd32vw553` `trng` template (hardware TRNG random values over USART0,
  PLLDIG/IRC16M clock bring-up). Hardware-validated on a GD32VW553 board.

### Changed

- GD32VW553 templates bumped to `hasard-gd32vw553-hal 0.17.0`.

## 0.73.0

### Added

- `gd32vw553` `tim-capture` template (TIMER1_CH1 input capture on PA1).
  Hardware-validated on a GD32VW553 board.

### Changed

- GD32VW553 templates bumped to `hasard-gd32vw553-hal 0.16.0`.

## 0.56.1

### Changed

- Docs aligned on `hasard-ch32 0.20.0` (root/CLI README CH32 version notes).


## 0.56.0

### Added

- `ch32v203c8t6` `crc-test` template (hardware CRC, wchisp flash). HW validated (PA15 blink PASS).

### Changed

- Templates bumped to `hasard-ch32 0.20.0`.


## 0.55.0

### Added

- `input_capture` TIM2/3/4 (CH1-4). HW validated (CH32V203C8T6, TIM2 PWM -> TIM3 capture loopback).
- `ch32v203c8t6` `tim2-capture` template.

### Changed

- Templates bumped to `hasard-ch32 0.19.0`.


## 0.54.0

### Added

- `iwdg` (independent watchdog) + reset-cause helpers. HW validated (CH32V203C8T6).
- `ch32v203c8t6` `iwdg-reset` template.

### Changed

- Templates bumped to `hasard-ch32 0.18.0`.


## 0.53.0

### Added

- USART1 DMA async IRQ (`dma-irq`): `write_dma_async`/`read_dma_async`/`duplex_dma_async`. HW validated (CH32V203C8T6, USART1 115200, DMA1 RX CH5 / TX CH4, loopback, irq_count>0).
- `ch32v203c8t6` `uart-dma-irq` template.

### Changed

- Templates bumped to `hasard-ch32 0.17.0`.


## 0.52.0

### Added

- `Uart1Rx::read_dma_blocking()` / `Uart1::duplex_dma_blocking()` (USART RX+TX DMA). HW validated (CH32V203C8T6, USART1 115200, DMA1 RX CH5 / TX CH4, loopback).
- `ch32v203c8t6` `uart-dma-rx` template.

### Changed

- Templates bumped to `hasard-ch32 0.16.0`.


## 0.51.0

### Added

- `Uart1Tx::write_dma_blocking()` (USART TX + DMA1). HW validated (CH32V203C8T6, USART1 115200, DMA1 CH4).
- `ch32v203c8t6` `uart-dma-tx` template.

### Changed

- Templates bumped to `hasard-ch32 0.15.0`.

## 0.50.0

### Added

- `Adc1::read_raw_dma()` (ADC1 + DMA1 CH1 burst). HW validated (CH32V203C8T6, PA1 pot).
- `ch32v203c8t6` `adc1-dma` template.

### Changed

- Templates bumped to `hasard-ch32 0.14.0`.

## 0.49.0

### Added

- `dma`: `read_u8_from_periph()`, `duplex_u8()` and `Spi::transfer_dma_blocking()` (full-duplex RX+TX). HW validated (CH32V203C8T6, SPI1 loopback PA7<->PA6, RX CH2/TX CH3, 200 transfers).
- `ch32v203c8t6` `spi1-dma-loopback` template.

### Changed

- Templates bumped to `hasard-ch32 0.13.0`.

## 0.48.0

### Added

- `dma-irq`: DMA1 TC/TE IRQ async waits (`dma::irq`), `Spi::write_dma_async`. Validated on hardware (CH32V203C8T6, SPI1 TX DMA1 CH3, irq_count>0).
- `ch32v203c8t6` `spi1-dma-irq` template.

### Changed

- Templates bumped to `hasard-ch32 0.12.0`.

## 0.47.0

### Added

- `ch32v203c8t6` `spi1-dma-tx`: SPI1 TX via DMA1 CH3 demo (LED status). DMA SPI TX validated on hardware (CH32V203C8T6, GC9A01 full-screen DMA writes).

### Changed

- Templates bumped to `hasard-ch32 0.11.0` (`dma::write_u8_to_periph`, `Spi::write_dma_blocking`).

## 0.46.0

### Added

- `ch32v203c8t6` DMA1 mem2mem driver (`hasard-ch32 0.10.0`: `dma::mem2mem_copy_u8/u16/u32`, `Dma1Channel`). Hardware-validated (CH32V203C8T6, u8/u16/u32 CH1-3).

### Changed

- Templates bumped to `hasard-ch32 0.10.0`.

## 0.45.0

### Added

- `ch32v203c8t6` `pwm-led-fade`: TIM1 PWM hardware fade on PA8 with PA15 CPU blink (async proof). Validated on hardware (CH32V203C8T6, 2026-12-22).

### Changed

- Templates bumped to `hasard-ch32 0.9.0` (PWM/TIM1-4 driver: `pwm::PwmTim1/2/3/4`, `pwm::Channel`, `pwm::Config`).

## 0.44.6

### Changed

- `ch32v203c8t6` `gc9a01-quirky`: use PA15 as LED (active-low, SWJ frees PA15) matching validated hardware; docs updated.

## 0.44.5

### Fixed

- `ch32v203c8t6` `gc9a01-quirky`: keep PC13 LED handle configured once (do not re-create/reconfigure it in the loop), so blink works with display active.

## 0.44.4

### Changed

- `ch32v203c8t6` `gc9a01-quirky`: blink onboard PC13 LED (active-low) alongside the counter; tidy main loop.

## 0.44.3

### Fixed

- `ch32v203c8t6` `gc9a01-quirky`: fix `flash.sh` to build/flash `gc9a01-quirky` bin (was `ssd1306`).
- `ch32v203c8t6` `spi1-loopback` / `adc1-pot`: fix `flash.sh` to build/flash the correct bin name.

## 0.44.2

### Added

- `ch32v203c8t6` `gc9a01-quirky`: GC9A01 240x240 SPI1 async (IRQ) example showing Quirky + counter, blinking PC13 LED. Uses `hasard-gc9a01` + `spi-irq`. Templates bumped to `hasard-ch32 0.8.2`.

## 0.44.1

### Changed

- `ch32v203c8t6` `spi1-loopback`: async SPI1 IRQ version (shows `irqs`, `spi-irq`). SPI IRQ validated on hardware (CH32V203C8T6 loopback). Templates bumped to `hasard-ch32 0.8.1`.

## 0.44.0

### Added

- `ch32v203c8t6` `spi1-loopback`: SPI1 master loopback example (PA5 SCK / PA6 MISO / PA7 MOSI, jumper MOSI<->MISO, result on SSD1306). Templates bumped to `hasard-ch32 0.8.0`.

## 0.43.16

### Changed

- `ch32v203c8t6` `adc1-pot`: use async ADC1 IRQ reads (`adc-irq`, shows `irqs`) instead of polling. ADC IRQ validated on hardware (CH32V203C8T6 PA1). Templates bumped to `hasard-ch32 0.7.7`.

## 0.43.15

### Added

- `ch32v203c8t6` `adc1-pot`: ADC1 blocking one-shot example (PA1 potentiometer, raw/mV on SSD1306). Templates bumped to `hasard-ch32 0.7.6`.

## 0.43.14

### Changed

- `ch32v203c8t6` `gpio-irq-button`: real async EXTI IRQ example (PA0 default, `gpio-irq`, shows `n` + `irqs`). EXTI IRQ validated on hardware (CH32V203C8T6, PA0-5/PA9/PA10/PA15; EXTI0-4/9_5/15_10). Templates bumped to `hasard-ch32 0.7.5`.

## 0.43.13

### Changed

- `ch32v203c8t6` `gpio-irq-button`: replace with a working polling-GPIO button template (PA0 switch, SSD1306, optional PC13 LED). The previous EXTI-IRQ version could freeze on this board because BOOT0 is a strap pin / EXTI IRQ dispatch was not reliable; GPIO polling is confirmed working on hardware.

## 0.43.12

### Changed

- `ch32v203c8t6` `gpio-irq-button`: default to BOOT0 PB8 (active-high, pull-down, EXTI8) like BL616 BOOT-button demo; keeps SCAN_PINS/board-config for boards where BOOT0 is not a runtime GPIO.

## 0.43.11

### Changed

- `ch32v203c8t6` `gpio-irq-button`: configurable board pins (`BTN_*`, `LED_*`, `OLED_ADDR`), optional `SCAN_PINS` mode to identify the real button GPIO, and notes for boards where BOOT0/PB8 is not a runtime GPIO IRQ source and LED is unconfirmed.

## 0.43.10

### Fixed

- `ch32v203c8t6` `gpio-irq-button`: fix template to use the actual CH32 template style (no executor macro/prelude/bind_interrupts; uses `time_driver::init()` + `block_on`), so it compiles.

## 0.43.9

### Fixed

- `ch32v203c8t6` `gpio-irq-button`: use onboard PA0 KEY/BOOT button (active-low, EXTI0) + blink onboard LED PC13 on press; no external button.

## 0.43.8

### Changed

- `ch32v203c8t6` `gpio-irq-button`: use onboard BOOT0/PA0 button (no external button) and blink onboard LED (PC13) on each press.

## 0.43.7

### Added

- New `ch32v203c8t6` / `gpio-irq-button` template: async EXTI button (PA0) with IRQ count on SSD1306.

### Changed

- Bump generated CH32 projects to `hasard-ch32 0.7.4` (`gpio-irq`/EXTI).

## 0.43.6

### Changed

- Bump generated CH32 projects to `hasard-ch32 0.7.3` (UART IRQ RX ring buffer).

## 0.43.5

### Fixed

- CH32 templates: wire `i2c-irq-ssd1306`/`uart-irq-ld2410c` into the CH32 build/memory/flash.sh selection (they were falling back to the ssd1306 flash script).

## 0.43.4

### Fixed

- `uart-irq-ld2410c` template: depend on `hasard-ch32 0.7.3` (`Uart1Rx::irq_count`) and correct `hasard-embedded-hal` version.

## 0.43.3

### Added

- New `ch32v203c8t6` / `uart-irq-ld2410c` template: LD2410C radar over async USART1 driven by PFIC interrupts (`uart-irq`), shows IRQ count on OLED.

### Changed

- Bump generated CH32 projects to `hasard-ch32` 0.7.1 (`uart-irq`).

## 0.43.2

### Fixed

- `ch32v203c8t6/i2c-irq-ssd1306` template: `flash.sh` builds/flashes the correct `i2c-irq-ssd1306` bin.

## 0.43.1

### Changed

- Document `ch32v203c8t6/i2c-irq-ssd1306` template in README (wiring/usage).

## 0.43.0

### Added

- New `ch32v203c8t6` / `i2c-irq-ssd1306` template: async I2C over real PFIC interrupts (`i2c-irq`), displays I2C IRQ handler count on SSD1306 (hardware-validated).

### Changed

- Bump generated CH32 projects to `hasard-ch32` 0.7.0 (PFIC interrupt dispatch + async IRQ I2C).

## 0.42.0

- Added `bl616` / `wifi-sdk-rust` template (HW-validated v1): Rust staticlib linked into Bouffalo SDK FreeRTOS/lwIP WiFi runtime (`GOT_IP` + Rust task). FreeRTOS is sole scheduler; no `hasard-executor`/smoltcp in this path.
- New build flow for WiFi template: `./build.sh` (uses `BL_SDK_BASE`, `WIFI_SSID`/`WIFI_PASS` or `ssid`/`pass`, RISC-V GCC toolchain).
- Template shows WiFi/IP status on SSD1306 (SCL=GPIO14 SDA=GPIO11, 1 card + 1 screen, no UART) like quirky examples.

## 0.41.5

- README: document `rtos-ssd1306-counter` (FreeRTOS) BL616 variant and flash command (`PORT=... BL_SDK_BASE=... ./flash.sh`).

## 0.41.4

- Fixed `rtos-ssd1306-counter` flicker: draw static frame once and update only the counter line (no full clear/redraw each frame). Documented RTOS vs `hasard-ssd1306`/executor usage.

## 0.41.3

- Fixed BL616 counter templates `flash.sh`: use Bouffalo SDK `flash_prog_cfg.py` `--partition-table/--output/--application/--standard` interface.

## 0.41.2

- Fixed BL616 counter templates `flash.sh` binary-name fallback (no unresolved placeholder).

## 0.41.1

- Fixed `rtos-ssd1306-counter` template: link FreeRTOS FFI crate (`use hasard_bl61x_rtos_ffi as _;`), remove unused import.

## 0.41.0

### Added

- New `bl616` / `rtos-ssd1306-counter` template: FreeRTOS task + SSD1306 counter using `hasard-bl61x-rtos-ffi` (requires `BL_SDK_BASE`).

### Changed

- Published `hasard-bl61x-rtos-ffi 0.1.0` (WIP, `sdk-c`) and removed debug OLED trap hooks from RTOS support C.

## 0.40.0

### Added

- New `bl616` / `ssd1306-counter` template: async counter on SSD1306 (I2C0 GPIO14/11, addr 0x3C), with `memory.x`/`build.rs`/`flash.sh` (validated on hardware).

### Changed

- Update generated projects to `hasard-bl61x-hal` 0.14.1, `hasard-esp32-c3-hal` 0.4.2, `hasard-ch32` 0.6.3 and `hasard-rp` 0.9.4.
- README: BL616 quick test command + troubleshooting (host-target CLI build, project name vs path, missing published HAL version, wrong serial port).

## 0.39.1

### Changed

- Update generated projects to `hasard-bl61x-hal` 0.14.1,
  `hasard-esp32-c3-hal` 0.4.2, `hasard-ch32` 0.6.3 and `hasard-rp` 0.9.4.

## 0.39.0

### Changed

- CLI help/README synced (BL616 flame/wdg-dma-ssd1306 examples). Docs emphasize `hasard-cli` as the ecosystem entry point.

## 0.38.0

### Changed

- BL616 `wdg-dma-ssd1306` template bumped to `hasard-bl61x-hal` 0.13.0 (DMA mem-to-mem fix validated on BL616DK).
- HAL dependency docs/quickstart notes for DMA reflect `copy_mem`/`wait()` timeout and non-cacheable alias handling.

## 0.37.1

### Fixed

- Replace `{{project_name}}`/`{{board_name}}` placeholders when generating templates.

## 0.37.0

### Added

- New `bl616` / `wdg-dma-ssd1306` template: DMA0 mem-to-mem copy + watchdog feed demo shown on SSD1306 (uses `hasard-bl61x-hal` 0.12.0).

### Changed

- BL616 templates bumped to `hasard-bl61x-hal` 0.12.0.

## 0.36.4

### Fixed

- `bl616/flame-ssd1306` template: fix dependency versions (`hasard-executor` 0.5.1, `hasard-time-driver` 0.3.1).

## 0.36.3

### Added

- New `bl616` / `flame-ssd1306` template: analog flame sensor (`AO`, GPADC) with
  ambient calibration and raw/level display on SSD1306. Default wiring: flame AO
  on GPIO12 (ADC CH6), SSD1306 on GPIO14/11.

### Changed

- Point BL616 templates at `hasard-bl61x-hal` 0.10.7 (adds GPADC ADC driver).

## 0.36.2

### Changed

- Point the BL616 servo template at `hasard-bl61x-hal` 0.10.6.
- Doc: warn that BL616DK GPIO17 is reserved by CAM/I2S (prefer GPIO12/11).

## 0.36.1

### Changed

- BL616 `servo` template: use `embedded-lie-fixed` (`Pose2`/SE2) for smooth fixed-point sweep, default signal pin set to GPIO12 (BL616DK-safe).

## 0.36.0

### Added

- New `bl616` / `servo` template: hobby-servo sweep on PWM v2 MC0 (GPIO12
  default, 50 Hz) using `embedded-lie-fixed` (SE2 `Pose2`) for smooth motion.
  Requires `hasard-bl61x-hal` 0.10.5.

### Changed

- Point the BL616 templates at `hasard-bl61x-hal` 0.10.5 (adds `pwm::Pwm`).
- BL616/ESP32-C3 GC9A01 templates: bump `hasard-gc9a01` to 0.4.1 and center text
  for round displays.
- README: document BL616 `boot-button` and `servo` examples (wiring/power notes).

## 0.35.0

### Added

- New `bl616` / `boot-button` template: BOOT button (GPIO2) GPIO-IRQ demo
  (rising/falling, CLIC `GPIO_INT0`) showing state on a GC9A01. Requires
  `hasard-bl61x-hal` 0.10.4.

### Changed

- Point BL616 templates at `hasard-bl61x-hal` 0.10.4 (GPIO input + interrupts).

## 0.34.3

### Fixed

- Reverted BL616 `gc9a01` template to bit-banged `SoftSpi` on GPIO10/16/12/13/15
  (the hardware SPI0 default pins were not validated on hardware and produced a black screen).

## 0.34.2

### Changed

- BL616 `gc9a01` template now uses hardware `Spi0` (SPI0 default pins) instead of bit-banged SPI; README wiring updated.

## 0.34.1

### Changed

- Document the BL616 GC9A01 (SPI, Quirky) template in the CLI README.

## 0.34.0

### Added

- New `bl616` / `gc9a01` template: GC9A01 240x240 round LCD on a BL616 over
  bit-banged SPI, with a Quirky sprite, color bring-up test and a running
  counter on the E907 executor. Requires `hasard-bl61x-hal` 0.10.0.

### Changed

- Point the BL616 templates at `hasard-bl61x-hal` 0.10.0 (adds `gpio::Output`,
  `spi::Spi0`, `spi::SoftSpi` and `delay::Delay`).

## 0.33.0

### Added

- New `bl616` / `ld2410c` template: LD2410C 24 GHz human-presence radar on
  `UART0` (GPIO21 TX / GPIO22 RX) with results on an SSD1306 OLED, on the
  E907 executor with the TIMER0 time driver. Requires
  `hasard-bl61x-hal` 0.9.0 (new `uart` driver).

### Changed

- The BL616 `flash.sh` now derives the binary name from `Cargo.toml`
  (override with `BINARY_NAME`) instead of hardcoding `quirky`, so it works
  for every BL616 template.
- Point the BL616 templates at `hasard-bl61x-hal` 0.9.0.

## 0.32.1

### Changed

- Point the BL616 `quirky` template at `hasard-bl61x-hal` 0.8.1,
  which re-arms a short TIMER0 backup wake in the compare handler
  (closes the wake/`wfi` race).

## 0.32.0

### Changed

- The BL616 `quirky` template runs the OLED as a `hasard-executor`
  task again, now on `hasard-executor` 0.5.0's `platform-riscv32-e907`
  idle (interrupts-enabled `wfi`), with HAL 0.8.0's `i2c-irq` and
  `time-driver` features enabled (TIMER0 compare wake). On
  E907 the generic section-guarded idle lost CLIC wakes because `wfi`
  with global interrupts disabled does not wake for pending CLIC
  interrupts; the E907 platform fixes the wake path itself, so no
  template-level workaround is needed. Projects generated with
  CLI 0.31.1 should update `hasard-bl61x-hal` to 0.8.0 and
  `hasard-executor` to 0.5.0, enabling `platform-riscv32-e907`
  (replacing `platform-riscv32`) plus `i2c-irq`/`time-driver`.

## 0.31.1 - 2026-12-14

### Changed

- Point the BL616 `quirky` template at `hasard-bl61x-hal` 0.7.1 and
  return its default to the proven polling configuration (local
  TIMER0 time driver under a small blocking executor) while the
  executor/CLIC wake path is finalized. The HAL `i2c-irq` and
  `time-driver` features remain available opt-in.

## 0.31.0 - 2026-12-14

### Changed

- Point the BL616 `quirky` template at `hasard-bl61x-hal` 0.7.0, whose
  `interrupt` module now exposes a generalized CLIC `bind` API and whose
  new `time-driver` feature provides `Timer0Driver`. The template itself
  defaults to the proven polling configuration (local TIMER0 time driver
  under a small blocking executor); enabling `i2c-irq`/`time-driver` and
  running the OLED as an executor task that sleeps in `wfi` remains
  opt-in while the CLIC wake path is finalized. Projects generated with
  CLI 0.30.0 must update `hasard-bl61x-hal` to 0.7.0.

## 0.30.0 - 2026-12-14

### Changed

- Enable `i2c-irq` in the BL616 `quirky` template and point it at
  `hasard-bl61x-hal` 0.6.0. Generated projects now initialize the BL616
  CLIC in `I2c0::new` and park async I2C waits on the `I2C0` interrupt
  instead of busy-polling, as a foundation for interrupt-driven work
  (background computation, WiFi, …). Projects generated with CLI 0.29.0
  must update `hasard-bl61x-hal` to 0.6.0 to get the feature.
- The template now cycles three screens every 200 ms — Quirky,
  `Hello Hasard!!`, inverted Quirky — with a running counter on every
  screen, as a proof-of-life test for the interrupt-driven I2C path.

### Validation

- Hardware-validated on a BL616DK board: the three-screen rotation and
  counter run continuously over interrupt-driven `I2C0` transfers.

## 0.29.0 - 2026-12-14

### Changed

- Point the BL616 `quirky` template at `hasard-bl61x-hal` 0.5.0, which
  requires `hasard-bl61x-pac` 0.4.0. Previously generated BL616 projects
  must update `hasard-bl61x-hal` to 0.5.0 (or regenerate with this CLI).

### Fixed

- The BL616 template displayed a black screen with HAL 0.4.0 / PAC 0.3.0:
  the PAC generated the BL602/BL702 I2C `config` layout (7-bit address at
  8:14, packet length at 16:23) instead of the BL616 layout (10-bit
  address at 8:17, packet length at 20:27), so every SSD1306 transfer was
  NACKed.

### Validation

- Hardware-validated on a BL616DK board: `flash.sh` flashes the Bouffalo
  bootheader image and the Quirky sprite is displayed on the SSD1306.

## 0.28.0 - 2026-12-14

### Added

- Added an executable `flash.sh` to the BL616 `quirky` template. It builds the
  release ELF, adds the Bouffalo bootheader with the Bouffalo Lab SDK,
  generates `flash_prog_cfg.ini`, and flashes boot2, the partition table and
  the firmware over UART. The script requires `BL_SDK_BASE` and supports
  `BOARD`, `PORT`, `BAUDRATE`, `PARTITION_TABLE`, `DTS` and `BOOT2` overrides.
- Added generated-project and shell-syntax coverage for the BL616 flash
  script.

### Changed

- Documented that BL616 flashing requires the
  [Bouffalo Lab SDK](https://github.com/bouffalolab/bouffalo_sdk), including
  the default `bl616dk` board, 4 MB partition table and BOOT/reset download
  sequence.

## 0.27.0 - 2026-12-14

### Added

- Added the `bl616` / `quirky` template: displays the Quirky mascot on a
  128x64 SSD1306 over I2C0 (GPIO14 SCL, GPIO11 SDA) and configures a 1 MHz
  polling Hasard time driver from TIMER0 on a 40 MHz XTAL. The template is a
  compile-checked example that still requires BL616 board bring-up and a
  Bouffalo-compatible image before it can be flashed.
- Added CLI help, validation and generation tests for the new template.

## 0.26.0 - 2026-12-14

### Changed

- Updated all CH32V203C8T6 templates to depend on `hasard-ch32` 0.6.1.

### Fixed

- The CH32 `ld2410c` template now counts USART receive errors by type
  (framing, noise, parity, overrun) instead of redrawing the OLED and pausing
  on every error; the counters are shown with the next complete frame.
- The CH32 `ld2410c` template now benefits from the `hasard-ch32` 0.6.1
  burst-based USART1 read: each radar frame is collected until the line goes
  idle, fixing the overruns at 256000 baud on the 8 MHz HSI clock that left
  the OLED stuck on `Waiting for UART...`.

## 0.25.0 - 2026-12-13

### Fixed

- The CH32 `ld2410c` template now accepts engineering-mode target frames
  (`0x01` data type) as well as normal frames (`0x02`), so a radar left in
  engineering mode is displayed instead of leaving the OLED waiting forever.

## 0.24.0 - 2026-12-13

### Breaking changes

- The CH32 `ld2410c` template no longer shows `UART: RX overrun` when a radar
  frame arrives while the OLED is being refreshed: the partial frame is
  discarded and the firmware resynchronizes on the next complete frame.
  Framing, noise and parity errors are still reported with the
  `check baud/pins` hint.
- The CH32 `ld2410c` template now runs I2C1 at 400 kHz to shorten the display
  refresh window.

## 0.23.0 - 2026-12-13

### Fixed

- The CH32 `ld2410c` template now keeps the `check baud/pins` hint visible
  when a USART1 receive error occurs while a previous radar reading is still
  displayed, instead of only showing it before the first frame.
- Documented the hint in the CLI and generated project READMEs.

## 0.22.0 - 2026-12-13

### Changed

- Updated all CH32V203C8T6 templates to depend on `hasard-ch32` 0.6.0.
- The CH32 `ld2410c` template now uses the robust USART1 API: parity and
  stop-bit configuration, baud-rate validation, and receive error reporting
  (overrun, framing, noise, parity) shown on the OLED.
- Documented the UART robustness improvements in the CLI and root READMEs.

## 0.21.0 - 2026-12-13

### Added

- Added the `ch32v203c8t6` / `ld2410c` template: reads LD2410C 24 GHz radar
  frames over USART1 (PA9 TX / PA10 RX, 256000 baud) and displays the target
  state plus moving and stationary distance/energy on a 128x64 SSD1306 over
  I2C1 (PB6/PB7). The generated firmware keeps the display on a shared
  asynchronous I2C bus and uses a persistent framebuffer, so the OLED is
  initialized once and updates are flushed without flicker.
- Added CLI help, validation and generation tests for the new template, and
  documented the command in the CLI and root READMEs.

## 0.20.0 - 2026-12-12

### Added

- Updated CH32 templates and documentation for `hasard-ch32` 0.5.0.
- Added USART1 TX/RX support documentation for PA9/PA10 at 115200 baud.

## 0.19.0 - 2026-12-12

### Added

- Added CH32 async I2C polling validation to the project examples.
- Updated CH32 templates and documentation for `hasard-ch32` 0.4.0.
- Added an OLED async I2C polling example with interrupt-driven I2C left
  experimental.

## 0.18.0 - 2026-12-12

### Changed

- Updated all CH32V203C8T6 templates to depend on `hasard-ch32` 0.3.0.
- Documented that CH32 I2C hardware validation covers blocking I2C and
  cooperative async polling, including reads, address NACK handling and
  transaction cancellation.

## 0.17.0 - 2026-12-11

### Changed

- Applied the shared asynchronous I2C bus and persistent SSD1306 framebuffer
  pattern to the remaining CH32 sensor templates (`aht10`, `lm75a`,
  `apds9960`, `apds9930`). Each keeps its display driver and 1 KiB framebuffer
  alive, initializes the OLED once at boot and flushes each update from RAM
  without blanking or flicker. The generated projects now depend on
  `hasard-embedded-hal` 0.5.2 and `hasard-sync` 0.3.2.
- The static `ssd1306` example already initialized the display once and is
  unchanged.

## 0.16.0 - 2026-12-11

### Added

- Added the `ch32v203c8t6` / `vl53l0x` template: reads a VL53L0X time-of-flight
  distance sensor (TOF200C module) and displays the distance and range status
  on a 128x64 SSD1306 over a shared I2C1 bus (PB6/PB7). The VL53L0X answers at
  `0x29`; the OLED uses `0x3C`; `XSHUT` must be tied high when the breakout
  exposes it.
- The generated firmware keeps the SSD1306 driver and its 1 KiB framebuffer
  alive on a shared asynchronous I2C1 bus, using `hasard-embedded-hal` 0.5.2
  and `hasard-sync` 0.3.2. The OLED is initialized once at boot; each update is
  drawn into the framebuffer in RAM and flushed in one pass, so the screen no
  longer blanks or flickers between measurements. The sensor is initialized
  before each measurement. When a measurement times out the OLED shows
  `VL53L0X no data`; when initialization fails it shows `VL53L0X absent` with
  the ID read on the bus (`I2C: no answer`, `ID 0xEE VL53L0X` or `ID: 0xNN`).
- Added CLI help, validation and generation tests for the new template, and
  documented the command in the CLI and root READMEs. The generated project
  depends on `hasard-vl53l0x` 0.1.0.

## 0.14.1 - 2026-12-11

### Fixed

- The CH32V203C8T6 `apds9930` template no longer reports `APDS9930 absent`
  while the sensor is still converting: it now polls the status register
  until both the ambient light and proximity measurements are valid (up to
  about 500 ms) before reading them. When a measurement is still not ready,
  the OLED shows `APDS9930 no data` and retries on the next cycle, while the
  ID diagnostics (`I2C: no answer`, `ID 0x39 APDS9930`, `ID 0x12 APDS9930`,
  `ID: 0xNN`, ...) are preserved.
- Updated the generated README and the CLI README to document the status
  polling and the `APDS9930 no data` state.

## 0.14.0 - 2026-12-10

### Added

- Added the `ch32v203c8t6` / `apds9930` template: reads an APDS-9930 ambient
  light and proximity sensor and displays the values on a 128x64 SSD1306
  over a shared I2C1 bus (PB6/PB7). The APDS-9930 address is fixed at `0x39`;
  the OLED uses `0x3C`.
- Added CLI help, validation and generation tests for the new template, and
  documented the command in the CLI and root READMEs. The generated project
  depends on `hasard-apds9930` 0.1.0. When initialization fails, the OLED now
  shows the identifier read on the bus (`I2C: no answer`, `ID 0x39 APDS9930`,
  `ID 0x12 APDS9930` or `ID: 0xNN`) to help diagnose wiring and clone-ID
  problems.

## 0.13.0 - 2026-12-10

### Added

- Added the `ch32v203c8t6` / `apds9960` template: reads an APDS-9960 ambient
  light, RGB and proximity sensor and displays the values on a 128x64 SSD1306
  over a shared I2C1 bus (PB6/PB7). The APDS-9960 address is fixed at `0x39`;
  the OLED uses `0x3C`.
- Added CLI help, validation and generation tests for the new template, and
  documented the command in the CLI and root READMEs. The generated project
  depends on `hasard-apds9960` 0.1.0. When initialization fails, the OLED now
  shows the identifier read on the bus (`I2C: no answer`, `ID 0x39 APDS9930`,
  `ID 0x29 APDS9900` or `ID: 0xNN`) to help diagnose wiring and clone-ID
  problems.

## 0.12.0 - 2026-12-10

### Added

- Added the `ch32v203c8t6` / `lm75a` template: reads an LM75A temperature
  sensor and displays the value on a 128x64 SSD1306 over a shared I2C1 bus
  (PB6/PB7). The LM75A defaults to address `0x48` (A0/A1/A2 low); the OLED
  uses `0x3C`.
- Added CLI help, validation and generation tests for the new template, and
  documented the command in the CLI and root READMEs. The generated project
  depends on `hasard-lm75a` 0.1.0.

## 0.11.1 - 2026-12-10

### Fixed

- The CH32V203C8T6 `aht10` example no longer stays on a black screen when the
  sensor is missing or miswired: the OLED is initialized first with a boot
  screen, then sensor errors are displayed as `AHT10 absent / check wiring`
  and retried every second.
- Added an `updates:` counter on the OLED to show that the firmware loop is
  running, and documented the reset/power-cycle step after flashing.

## 0.11.0 - 2026-12-10

### Fixed

- Fixed the generated CH32V203C8T6 `aht10` `flash.sh`: it was truncated after
  the timeout message (missing closing `EOF`, `exit 1` and `fi`) and failed
  with a premature end-of-file syntax error. A `bash -n` check now guards the
  generated CH32 scripts in the integration tests.

## 0.10.1 - 2026-12-10

### Fixed

- Clarified the CLI README with a supported-combinations table and per-board
  sections for install, quick start, wiring and flashing.
- Completed the changelog for the 0.10.0 AHT10 release and aligned the README
  and package version with 0.10.1.

## 0.10.0 - 2026-12-10

### Added

- Added the `ch32v203c8t6` / `aht10` template: reads an AHT10 temperature and
  humidity sensor and displays the values on a 128x64 SSD1306 over a shared
  I2C1 bus (PB6/PB7). The AHT10 uses the fixed address `0x38` and the OLED
  `0x3C`.
- Added CLI help, validation and generation tests for the new template, and
  documented the command in the CLI and root READMEs. The generated project
  depends on `hasard-aht10` 0.1.1.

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

- Update templates to `hasard-rp` 0.9.1, `hasard-cyw43` 0.7.3,
  `hasard-cyw43-pio` 0.9.1, `hasard-esp32-c3-hal` 0.3.3,
  `hasard-executor` 0.4.2, and `hasard-time` 0.5.2.

## 0.7.0 - 2026-12-06

### Changed

- Update Pico 2 and Pico 2 W templates to `hasard-rp` 0.9.0.
- Update Pico 2 W templates to `hasard-cyw43-pio` 0.9.0.

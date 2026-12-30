# Changelog

## 0.21.0 - 2026-12-30

### Changed

- Aligned `hasard-executor` to `0.6.0`.

## 0.20.0

### Added

- `crc`: hardware CRC (Ethernet/MPEG-2, poly `0x04C11DB7`, init `0xFFFF_FFFF`) with `feed_u32`/`feed_u32s`/`feed_bytes` and IDR. HW validated (CH32V203C8T6, `crc-test` template, PA15 blink PASS).
- `rcc::enable_crc()`.
- `ch32v203c8t6` `crc-test` template.


## 0.19.0

### Added

- `input_capture`: TIM2/3/4 input capture (CH1-4, rising/falling, 16-bit free-running counter). HW validated (CH32V203C8T6, TIM2_CH1 PWM 1 kHz PA0 -> TIM3_CH1 capture PA6 loopback, 20 periods 800..1200 us).
- `ch32v203c8t6` `tim2-capture` template.


## 0.18.0

### Added

- `iwdg`: independent watchdog (`Iwdg::new`/`new_ms`, `pet()`), LSI enable, reset-cause read/clear (`rcc::reset_cause`/`clear_reset_cause`, incl. `iwdg`). HW validated (CH32V203C8T6, watchdog reset detected, stable PASS loop).
- `ch32v203c8t6` `iwdg-reset` template.


## 0.17.0

### Added

- `dma-irq`: `read_u8_from_periph_async()`, `duplex_u8_async()`.
- `Uart1Tx::write_dma_async()`, `Uart1Rx::read_dma_async()`, `Uart1::duplex_dma_async()` (USART DMA1 TC/TE IRQ). HW validated (CH32V203C8T6, USART1 115200, DMA1 RX CH5 / TX CH4, PA9<->PA10 loopback, 10x15B, irq_count>0).
- `ch32v203c8t6` `uart-dma-irq` template.


## 0.16.0

### Added

- `Uart1Rx::read_dma_blocking()` and `Uart1::duplex_dma_blocking()` (USART RX/TX over DMA1). HW validated (CH32V203C8T6, USART1 115200, DMA1 RX CH5 / TX CH4, PA9<->PA10 loopback, 10x15B OK).
- `ch32v203c8t6` `uart-dma-rx` template.


## 0.8.2

### Added

- `spi::ExclusiveDevice<BUS, CS>`: async `SpiDevice<u8>` wrapper over `SpiBus + CS` pin (for drivers like GC9A01 that require `SpiDevice`).

## 0.8.1

### Added

- `spi-irq` feature: async SPI1/SPI2 master transfers (TXE/RXNE IRQ wake via PFIC, `irq_count()`, `embedded_hal_async::spi::SpiBus`).

### Notes

- SPI1 async IRQ validated on CH32V203C8T6 (PA7<->PA6 loopback: `tx==rx`, `ok` increments, `bad=0`, `irqs` increments).

## 0.8.0

### Added

- `spi` module: blocking SPI1/SPI2 master driver (`Spi::new_spi1`/`new_spi2`, `SpiBus<u8>`, mode 0-3, 8-bit MSB, software NSS, configurable baud divider). Default pins SPI1: PA5=SCK, PA6=MISO, PA7=MOSI; SPI2: PB13/14/15.
- `rcc::enable_spi1()` / `rcc::enable_spi2()`.
- GPIO pin aliases for SPI pins (PA5/PA6/PA7, PB13/PB14/PB15).

### Notes

- SPI1 validated on CH32V203C8T6 with MOSI<->MISO loopback (PA7<->PA6): `tx==rx`, `ok` increments, `bad=0`.

## 0.7.7

### Added

- `adc-irq` feature: async ADC1 one-shot reads (`read_raw_async`/`read_mv_async`) waiting on EOC IRQ via PFIC, with `irq_count()` (same pattern as `i2c-irq`/`uart-irq`/`gpio-irq`).

### Notes

- ADC async IRQ path validated on CH32V203C8T6 (PA1/ADC1_CH1 potentiometer: raw/mV moves and `irqs` increments).

## 0.7.6

### Added

- `adc` module: blocking one-shot ADC1 driver (`Adc1`, `read_raw`/`read_mv`, 12-bit, software trigger, timeout). Channels PA0-PA7/PB0-PB1.
- `gpio::Mode::Analog` for ADC input pins.
- `rcc::enable_adc1()` / `rcc::set_adc_prescaler()`.

### Notes

- Validated on CH32V203C8T6 (PA1/ADC1_CH1 potentiometer: raw/mV ~0 at GND, rises to ~4095/~3300 mV at 3.3 V).

## 0.7.5

### Fixed

- `exti` / `gpio-irq`: clear EXTI pending flag in the IRQ handler and latch the event in software, preventing an EXTI interrupt storm (CPU freeze) on edge events. Validated on CH32V203C8T6 (PA0-PA5/PA9/PA10/PA15 and PB1/EXTI1; EXTI0-4/9_5/15_10 covered: `n` and `irqs` increment, pressed/released OK).

## 0.7.4

### Added

- `exti` module + `gpio-irq` feature: EXTI GPIO interrupts (`ExtiInput`) with PFIC dispatch/waker helpers and level/edge wait APIs. (GPIO IRQ path is still being hardware-validated on CH32V203C8T6; see CLI `gpio-irq-button` template.)

## 0.7.3

### Added

- `uart-irq` feature: interrupt-driven async USART1 waits (PFIC `USART1` IRQ
  wakes RX/TX tasks), same pattern as `i2c-irq`. Cooperative polling remains
  the default without the feature.

## 0.7.0

### Added

- `interrupt` module: PFIC init + IRQ enable/disable helpers, and
  `riscv-rt` external interrupt dispatch (`_dispatch_core_interrupt`)
  routing CH32V203 PFIC IRQs (e.g. I2C1_EV/ER) to `ch32-metapac`'s
  `__EXTERNAL_INTERRUPTS` (requires `rt`).
- `i2c-irq` (async I2C): IRQ-driven waits now wired through PFIC dispatch;
  `I2c::irq_count()` exposes handler entries for validation.

### Changed

- `rt` feature enables `riscv-rt/custom-interrupts` so the HAL owns core
  interrupt dispatch.
- Interrupt-driven async I2C hardware-validated on CH32V203C8T6 + SSD1306
  (IRQ handler entries observed).

## 0.6.3

### Changed

- Add a `hasard-cli` quickstart to the README and update its dependency examples.

## 0.6.2

### Changed

- Require `hasard-executor` 0.5.0 (the `platform-riscv32` behavior is
  unchanged; the generic RISC-V platform just moved to a new minor
  version).

## 0.6.1 - 2026-12-14

### Fixed

- `uart`: at high baud rates (e.g. 256 000 on the 8 MHz HSI) a byte-by-byte
  read loop could not keep up with the one-byte receive register, so every
  frame was cut by an overrun. `read_*` now collects a whole burst in a tight
  loop, until the line goes idle, before returning.

## 0.6.0 - 2026-12-13

### Added

- USART1 configuration now supports optional even/odd parity and one or two
  stop bits in addition to the baud rate and PCLK2 frequency.
- Baud rates are computed from PCLK2 and rejected with `Error::InvalidConfig`
  when the divider is out of range or more than 1 % off. The pure divider
  logic lives in a host-tested module.
- Receive errors are now reported as `Overrun`, `Framing`, `Noise` and
  `Parity`, with `Display` and `core::error::Error` implementations. The
  faulty byte is discarded; bytes already received are returned before the
  error is reported by the next call.
- Added `read_ready`, `write_ready`, `write_async`, `write_all_async` and
  `flush_async` for cooperative polling, plus `fmt::Write` on the TX half.
- A `Uart1` guard now rejects a second instance with `Error::AlreadyInUse`;
  the USART is switched off when both halves are dropped.
- The RX pin is configured with a pull-up so an idle or floating line does not
  generate framing and noise errors.

### Changed

- `Async` reads are cancel-safe and copy every byte that is ready; writes and
  flushes have explicit async equivalents.
- UART documentation now covers the receive/error behavior, lifetime rules and
  cooperative-polling constraints.

## 0.5.0 - 2026-12-12

### Added

- Added USART1 blocking TX/RX and cooperative async RX support for CH32V203.
- Added PA9/PA10 default USART1 pins and 115200 8N1 polling support.
- Added a hardware UART polling example validated through ESP32-C3 GPIO20 RX.

## 0.4.0 - 2026-12-12

### Added

- Added an OLED hardware example using `embedded-hal-async::i2c::I2c` with
  cooperative polling on CH32V203C8T6.
- Added hardware validation of async I2C OLED initialization and flush through
  I2C1 on PB6/PB7.

### Changed

- Cooperative async I2C polling is now a supported and hardware-validated mode.
- Interrupt-driven I2C remains experimental and is excluded from the hardware
  validation of this release.

## 0.3.0 - 2026-12-12

### Added

- Hardware-validated blocking I2C master and cooperative async I2C polling on
  the CH32V203C8T6.
- Hardware validation for the SSD1306 OLED on I2C1 at PB6/PB7 and address
  `0x3C`.
- Hardware validation of the I2C diagnostic for 1-, 2-, 3- and 4-byte reads,
  address NACK handling and transaction cancellation with polling mode.

### Changed

- `i2c-irq` remains experimental: interrupt-driven I2C waits are not included
  in the hardware-validation result of this release.
- Documentation now distinguishes blocking I2C, cooperative async polling and
  interrupt-driven I2C waits.

## 0.2.2 - 2026-12-09

### Added

- Added the CH32V203C8T6 SSD1306 I2C hardware example.
- Added I2C1/I2C2 blocking and async master support.
- Added I2C1 pins PB6/PB7 and I2C2 pins PB10/PB11.
- Added the `i2c-irq` feature and polling I2C compatibility fixes.
- Added the SYSTICK-backed `time-driver` configuration.
- Added CH32 V4B-specific GPIO alternate/open-drain configuration fixes.

### Changed

- `ch32-metapac` now supplies the peripheral registers and memory metadata.
- The crate requires an exact CH32V203C8T6 chip feature.

### Publication

- Version 0.2.2 is the first CH32 release prepared for crates.io after the
  migration to `hasard-*` package names.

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

- Renamed the ecosystem package and Rust library prefix from `hazard3-*` / `hazard3_*` to `hasard-*` / `hazard_*` for `hasard-ch32`. Package versions are unchanged.
## 0.1.0

- Initial CH32V203 HAL scaffold.
- Uses QingKe V4B runtime support directly.
- Removed the separate PAC wrapper dependency.

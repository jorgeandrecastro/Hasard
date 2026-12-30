# Changelog

## 0.18.1 - 2026-12-30

### Changed

- Aligned `hasard-gd32vw553-pac` to `0.1.4`.
- Published the current HAL status and hardware-validation documentation
  without changing the HAL API.

## 0.18.0 - 2026-12-30

### Changed

- Aligned `hasard-gd32vw553-pac` to `0.1.3`.
- Updated the README status to describe the current HAL release and its
  documented hardware-validation coverage.

## 0.17.0

- TRNG (`trng` module): hardware random number generator driver
  (enable AHB2 clock/reset, poll `STAT.DRDY`, read `DATA`, clear/restart
  on CECS/SECS). Adds `Trng::enable_plldig_irc16m()` (bring up PLLDIG from
  IRC16M without switching the system clock; TRNG kernel clock is
  `PLLDIG/(TRNGCKDIV+1)`) and `set_clock_divider()`. Hardware-validated
  via the CLI `trng` template (random `rnd=0x...` values over UART).

## 0.16.0

- TIMER input capture (`timer` module): `CaptureChannel` /
  `Timer{0,1,2}Capture<CH>` (rising/falling/both, polling
  `wait_capture`/`try_read_capture`, raw compare access).
  Hardware-validated via the CLI `tim-capture` template (PA1 /
  TIMER1_CH1 rising edges, `cap=0x...` values incrementing).

## 0.8.0

- ADC (`adc` module): blocking single-shot driver (software
  trigger + EOC polling), clock prescaler and sample-time config,
  external channels 0-8 plus internal temperature (9) and Vrefint
  (10). No calibration (none exists in the SPL for this ADC).
  Hardware-validated via the CLI `adc-temp` template (stable die
  temperature ~24 C and Vrefint ~1155 mV over UART).

## 0.7.0

- Delay: blocking busy-wait on the SysTimer `MTIMER` (`delay`
  module, `DelayNs` trait; selects `MTIMECTL.CLKSRC=1` on creation).
- Timer PWM (`timer` module): TIMER0/1/2 channels 0-3 via raw
  register offsets (prescaler/period computed from the input
  clock, duty by ticks or percent). Hardware-validated via the CLI
  `pwm-led-fade` template (external LED on PA2/TIMER1_CH2).
- Watchdog (`wdg` module): FWDGT on IRC32K (enables+latches the
  RCU IRC32K oscillator, prescaler DIV4-DIV256, reload, `feed()`).
  Hardware-validated via the CLI `iwdg-reset` template (reset-cause
  flags over UART, deliberate starvation reset loop).

## 0.6.0

- SPI: blocking SPI0 master driver (`spi` module): modes 0-3,
  prescaler computed from the input clock, software NSS.
  Implements `embedded-hal` + `embedded-hal-async` `SpiBus<u8>`
  (async transfers are cooperative) and an `ExclusiveDevice<BUS, CS>`
  wrapper (mirroring the CH32 HAL) implementing both `SpiDevice`
  traits, including `TransferInPlace`/`DelayNs` operations.
  Hardware-validated via the CLI `st7789v` template (ST7789V TFT:
  Quirky + counter + LED blink).

## 0.5.0

- UART async IRQ (`uart-irq` feature): `write_async`/`read_async`/
  `flush_async` park on TX/RX interrupts with per-instance handlers
  that mask CTL0 sources before waking (same pattern as I2C IRQ);
  overrun reported as `uart::Error::Overrun`. Without the feature,
  async methods poll cooperatively. Hardware-validated via the CLI
  `quirky-async` template UART echo task.

## 0.4.3

- Fix SysTimer time driver losing wakes with concurrent timers: the
  single parked-waker slot is replaced by 4 slots deduplicated by
  `Waker::will_wake`; the compare handler wakes every parked task
  and re-arms a backup, or parks the compare at `u64::MAX` when
  idle. With a single slot, a second task parking on `Timer`
  overwrote the first task's waker (e.g. LED + OLED tasks in the
  `quirky-async` template: LED blinking, OLED task never waking).

## 0.4.2

- Docs: ECLIC runtime, SysTimer time driver and async I2C IRQ are now
  hardware-validated (CLI `quirky-async` template on a GD32VW553-IOT-V2
  style board, after the 0.4.1 trap-storm fix). No code change.

## 0.4.1

- Fix async I2C trap storm: the EV/ER handlers now mask the I2C
  interrupt sources (CTL0 TIE/RBNEIE/NACKIE/STPDETIE/ERRIE) before
  waking the parked transfer (per-instance handlers), and `park`
  re-arms them at each wait. Previously a level source re-trapped
  forever after `mret`, starving the task (black screen on the
  `quirky-async` template while the blocking `quirky` worked).

## 0.4.0

- ECLIC runtime (`interrupt` module, internal `_eclic` feature) adapted
  from the BL61x CLIC runtime to the Nuclei N307 ECLIC: `mtvec` CLIC
  mode 3 + `MTVT` vector table, trap-entry asm saving caller-saved
  registers, `mnxti` claim/complete dispatch, `bind`/`pend`/`unbind`
  API, `_dispatch_core_interrupt`/`_dispatch_exception` overrides.
  Enables `riscv-rt/custom-interrupts` + `custom-exceptions`.
- Time driver (`time_driver` module, `time-driver` feature): SysTimer
  `MTIMER`/`MTIMERCMP` driver (ECLIC line 7) with backup re-arm,
  generic over MTIMER/tick frequencies.
- Async I2C IRQ (`i2c-irq` feature): EV/ER handlers park the transfer
  waker; segmented async waits with NACK detection. Without the
  feature, async transfers keep the cooperative-polling fallback
  (CH32 pattern). One transfer parked at a time.
- `executor-thread` feature on `hasard-executor/platform-riscv32-n307`
  (new in hasard-executor 0.6.0): `wfi` with interrupts enabled.
- Not yet validated on hardware (ECLIC runtime and SysTimer driver are
  compile-verified only; bring-up via the CLI `quirky-async` template).

## 0.3.1

- Docs: I2C0/GPIO-AF path hardware-validated via the CLI
  `gd32vw553`/`quirky` template (SSD1306 counter increments per screen
  change on a GD32VW553-IOT-V2 style board, tyutool ISP flash).
  No code change.

## 0.3.0

- I2C: `embedded-hal-async` `i2c::I2c` implementation on top of the
  blocking polling transfers (e.g. for `hasard-ssd1306`, which only
  ships the async API). New dependency: `embedded-hal-async`.

## 0.2.0

- I2C: blocking master driver for `I2C0`/`I2C1` (`i2c` module): AUTOEND
  byte-count transfers in 255-byte chunks, repeated-START write+read,
  NACK detection with best-effort STOP, poll timeouts, TIMING computed
  from the caller-supplied input clock (equal SCL low/high periods).
  Implements the `embedded-hal` 1.0 `i2c::I2c` trait (7-bit).
- GPIO: `Pin::into_alternate_function_open_drain` (open-drain + pull-up)
  for I2C SCL/SDA pins.

## 0.1.0

- Initial HAL skeleton for the GD32VW553, following the `hasard-bl61x-hal`
  conventions: PAC re-exported as `pac`, `riscv_rt::entry` re-exported under
  the `rt` feature, `gd32vw553` chip feature forwarded to the PAC.
- GPIO: typed `Pin<PORT, N>` handles converted to `Input`/`Output`/`Alternate`
  (mode, pull-up/pull-down, alternate function, output speed), port clock
  enabled on conversion, `embedded-hal` digital `InputPin`/`OutputPin`.
- UART: blocking 8N1 polling driver for `USART0`/`UART1`/`UART2`
  (`Uart<R>` over the shared PAC register block), baud divider from the
  caller-supplied input clock, inherent byte API and `fmt::Write`
  (embedded-hal 1.0 no longer ships serial traits).
- `blinky_uart` example (PB2 LED + UART1 TX banner), compile/link verified
  for `riscv32imafc-unknown-none-elf`. Not yet validated on hardware.
- Known gaps: no clock-tree configuration, no timeouts, no interrupt/ECLIC
  runtime (inherited `riscv-rt` 0.18 limitation), no I2C/SPI/timer/delay yet.

## 0.9.0 - 2026-12-24

- GPIO: async edge waits behind `gpio-irq` (`wait_for_rising_edge` /
  `wait_for_falling_edge`) on EXTI lines routed through SYSCFG, serviced by
  ECLIC lines 25-29/42/59 (shared handler clears PD and latches in
  `EXTI_FIRED` before waking; SYSCFG clock enabled on configure). Without
  `gpio-irq`, edge waits poll the pin level cooperatively.
- CLI: `gpio-irq-button` template (PA2 3-pin switch -> LED PC13 toggle +
  UART log), hardware-validated on a GD32VW553 board.

## 0.10.0 - 2026-12-24

- GPIO: `wait_for_any_edge()` and per-line EXTI wakers (distinct lines can be
  awaited concurrently; one waiter per line). Polling fallback handles any-edge.
  Edge-wait docs note the EXTI line/port sharing constraint.

## 0.16.0 - 2026-12-25

- Timer: `CaptureChannel` / `Timer{0,1,2}Capture<CH>` input capture (polling),
  rising/falling/both, raw counter value. Hardware-validated (TIMER1_CH1 PA1).
- CLI: `tim-capture` template (GD32VW553).

## 0.15.0 - 2026-12-25

- SPI: `write_dma`/`transfer_dma` (DMA IRQ, SRAM) + `SpiBus` async write routed
  through validated blocking DMA path (SRAM-only, flash fallback) to avoid
  ST7789V color corruption seen with IRQ-wait write path. Hardware-validated
  (ST7789V Quirky/text/counter/LED).
- DMA: async wait tracks completion via atomic state (race-safe).

## 0.14.0 - 2026-12-25

- DMA async (`dma-irq`): `dma::wait_async` / `transfer_async` (ECLIC IRQ/waker,
  CH0-7, FTF/error), non-blocking.
- UART async DMA: `Usart::{write_all_dma, read_exact_dma}` (TX CH7 / RX CH2,
  SUBPERI4, SRAM bounce/buffer). Hardware-validated (echo).

## 0.13.0 - 2026-12-25

- UART: `read_exact_dma_blocking` (USART0 RX DMA CH2/SUBPERI4, SRAM), hw-validated.
- SPI: `transfer_dma_blocking` + DMA-routed `transfer` (full-duplex SRAM, TX+RX).
- Docs/mapping: USART0 RX = CH2/SUBPERI4; DMA SRAM-only note reinforced.

## 0.12.0 - 2026-12-24

- SPI DMA fix: `with_tx_dma(tx_ch, rx_ch, subperi)` (TX+RX drain, continuous),
  flash-resident buffers fall back to CPU (DMA cannot read flash on GD32VW553).
  ST7789V sprite+text hardware-validated. (Replaces the buggy 0.11.0 SPI DMA API.)
- UART: `read_exact_dma_blocking(ch, subperi, &mut buf)` (USART0 RX DMA,
  CH2/SUBPERI4; SRAM buffer). Hardware-validated (echo test).
- SPI: `transfer_dma_blocking` / DMA-routed `transfer` for full-duplex SRAM
  buffers (TX+RX). DMA mapping doc updated (USART0 RX CH2/SUBPERI4).

## 0.11.0 - 2026-12-24

- DMA: blocking single-data driver (`dma` module, CH0-7), memory↔peripheral,
  FTF/error handling. **GD32VW553 DMA reads SRAM only** (flash-resident data is
  not DMA-readable) — copy to an SRAM buffer or let the helpers fall back.
- UART: `write_all_dma_blocking(ch, subperi, data)` (USART0 TX = CH7/SUBPERI4),
  SRAM bounce buffer. Hardware-validated via `uart-dma-tx`.
- SPI: `write_dma_blocking` / `Spi::with_tx_dma(tx_ch, rx_ch, subperi)` (SPI0
  TX=CH3 RX=CH2 SUBPERI3) routes `SpiBus` writes through a continuous DMA TX+RX
  transfer (RX drained to avoid full-duplex overrun/banding). Flash-resident
  buffers fall back to CPU; SRAM buffers use DMA. Hardware-validated on ST7789V
  (Quirky sprite + text clean).
- CLI: `uart-dma-tx` template (GD32VW553), hardware-validated (DMA ticks + LED).

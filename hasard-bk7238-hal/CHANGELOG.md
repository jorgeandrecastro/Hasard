# Changelog

## 0.8.0 - 2027-01-02

### Added

- Minimal polling SARADC (`adc` module): `Adc::new/read`, channels ADC1-ADC6 (BK7238/XH-WB3S mapping: ADC1=P26, ADC2=P24, ADC3=P20, ADC4=P28, ADC5=P1, ADC6=P10).
- `Pin::into_analog()` for ADC-capable pins.

### Notes

- ADC validated on BK7238 XH-WB3S with potentiometer on P20 (ADC3): raw ~5..920.

## 0.7.0 - 2027-01-02

### Added

- GPIO IRQ helpers: `IrqMode`, `enable_irq`, `disable_irq`, `clear_irq`, `irq_pending` (validated on BK7238 XH-WB3S, P7 rising edge with button module).

## 0.6.0 - 2027-01-02

### Added

- GPIO input helpers: `into_input`, `into_input_pullup`, `into_input_pulldown`, `is_high`, `is_low` (validated on BK7238 XH-WB3S with P7 input/output test).

### Changed

- `blink` example uses timer delay + watchdog feed (prevents bootloader watchdog reset loop).

## 0.5.0 - 2027-01-01

### Added

- Minimal PWM support (`pwm` module): PWM groups 0..2, prescaler, mode/raw
  `t1..t4` timing, `set_duty_ticks` and channel enable/disable.
- `examples/pwm_oled.rs`: OLED/UART demo fading external LEDs on P7/P8/P9.

### Notes

- PWM timing/mode semantics were reverse-engineered on hardware (no BK7238 PWM
  driver in the local SDK). Validated on XH-WB3S: P6 PWM0 `func1 G0C0 m1`, P7
  PWM1 `func0 G0C1 m1`, P8 PWM2 `func0 G1C0 m1`, P9 PWM3 `func0 G1C1 m1`
  (1 kHz, `t1=0,t2=duty,t3=0,t4=period`, prescaler 25). Other pins/channels
  remain unconfirmed.

## 0.4.0 - 2027-01-01

### Added

- Shared TIMER1/TIMER2 IRQ dispatcher (`timer` module) on `IRQ_TIMER`: periodic
  and one-shot callbacks, W1C pending-bit clearing for TIMER0..2, channel
  stop/start and IRQ-safe CPSR save/restore helpers.
- Real `hasard-time-driver` `schedule_wake` support (feature `time-driver`):
  TIMER2 one-shot alarm with fixed waker slots for `hasard_time::Timer`/`Ticker`.
- `examples/async_tick.rs` (hardware-validated on XH-WB3S): async OLED/UART/LED
  demo showing `Timer::after(500ms)` wake and a 1 Hz TIMER1 IRQ counter.

### Changed

- `time_driver::now_micros()` is IRQ-safe (CPSR masked while reading/updating
  the TIMER0 high-word state); `time_driver::init()` initialises the shared
  timer dispatcher.
- `examples/irq_tick.rs` migrated to the shared `timer` dispatcher API.

## 0.3.0 - 2027-01-01

### Added

- Minimal ICU IRQ dispatch (`interrupt` module): line handlers for IRQ
  `0..=15`, enable/disable/pending/clear helpers, CPSR IRQ mask/unmask and
  an ARM IRQ trampoline in `rt`.
- Bootloader-compatible exception routing: `reset_handler` installs the IRQ
  entry in the low-SRAM handler table at `0x0040_0000` (matching the SDK
  `intc_init` convention) and traps in the other bootloader pointer slots;
  `irq_boot_handler` pops the `r0`/`r1` pushed by the bootloader's low-vector
  stub before entering the trampoline.
- `examples/irq_tick.rs` and the CLI `bk7238/irq-tick` template: TIMER1 1 Hz
  interrupt, SSD1306 OLED heartbeat/tick display, UART2 logs, LED toggle and
  watchdog feed.

### Fixed

- TIMER1 interrupt clearing uses the W1C bit in `TIMER0_2_CTL`; IRQ dispatch
  was validated on NiceMCU XH-WB3S after fixing the bootloader low-vector
  handler pointer at `0x0040_0000`.

## 0.2.1 - 2026-12-30

### Documentation

- Published documentation-only status correction for the standalone ARM
  Thumb HAL. No runtime or API change.

## 0.2.0 - 2026-12-30

### Changed

- Aligned `hasard-time` dependency constraints with the current `0.5.2` release.
- Updated the crate status documentation: this remains a standalone
  polling HAL for ARM Thumb and its companion PAC is published as
  `hasard-bk7238-pac` 0.1.0.

## 0.1.0

- Initial minimal HAL for the Beken BK7238, companion of
  `hasard-bk7238-pac` 0.1.0: boot runtime (classic vectors + reset
  handler, `bk7238.x` linker script adapted from the SDK
  `bk7238_bsp.lds`), GPIO helpers (output, I2C2 P24/P26, UART2 P0/P1,
  UART1 P10/P11), polling I2C2 master (embedded-hal blocking +
  async-ready traits, SDK state machine translated to SI polling),
  polling UART2 logger plus `Uart1`/`enable_uart1_clocks` for the
  bootloader console, watchdog refresh (`wdt::feed`), TIMER0
  free-running microsecond tick with optional `hasard-time-driver`
  registration, CPSR-based critical-section implementation behind
  `critical-section-impl`.
- Hardware bring-up fixes validated on NiceMCU XH-WB3S:
  - TIMER0 now reads the live count through `TIMER0_2_READ_CTL` and
    `TIMER0_2_READ_VALUE` (`TIMER_BASE + 0x14`, absent from the
    generated PAC), instead of the constant period register
    `timer0_cnt`, and extends it to a monotonic 64-bit microsecond
    clock across the ~165 s wrap.
  - GPIO/I2C mux values corrected: F1 (function `0`) for UART2 P0/P1
    and UART1 P10/P11, mode 4 (value 3) for I2C2 SCL on P24, mode 3
    (value 2) for I2C2 SDA on P26.
  - UART1 bootloader console config fixed (`0x0000E01B`, P11 function
    `0`).
  - I2C2 state machine fixes: STOP after the last byte, correct
    `SMBUS_STA`/`SMBUS_ACK` handling, `BUSY` bit 15, and bus-idle wait
    before START.
  - `quirky` uses a real 1 s TIMER0 delay (was too fast) and feeds the
    bootloader-enabled watchdog on every frame (`wdt::feed`, two-key
    reload `0x5A` / 200 µs / `0xA5`, period read from `ctrl_reg`),
    fixing the reset around 12 s.
  - Release profile keeps ELF symbols (`strip = false`) so ltchiptool
    can find `_vector_start`.
- `quirky` example: SSD1306 OLED demo (sprite + text + counter
  screens, UART2 logs, LED toggle, watchdog feed) through
  `hasard-ssd1306`. Builds/links for `thumbv5te-none-eabi` (nightly,
  build-std core), packages with ltchiptool `elf2bin xh-wb3s` into a
  flashable BK7238 app image and is hardware-validated on XH-WB3S.

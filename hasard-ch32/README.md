# hasard-ch32

Async + blocking RISC-V HAL for WCH CH32 microcontrollers (Hasard ecosystem).

Targets **CH32V203C8T6** (QingKe V4B, `riscv32imac-unknown-none-elf`) using
[`ch32-metapac`](https://crates.io/crates/ch32-metapac) for registers and
`riscv-rt` for startup/interrupt dispatch.

## Quick start (recommended: `hasard-cli`)

```sh
cargo install hasard-cli
hasard-cli new my-ch32 --chip ch32v203c8t6 --example ssd1306
cd my-ch32 && ./flash.sh
```

Examples available: `ssd1306`, `i2c-irq-ssd1306`, `aht10`, `lm75a`, `apds9960`,
`apds9930`, `vl53l0x`, `ld2410c`, `uart-irq-ld2410c`, `uart-dma-tx`, `uart-dma-rx`, `uart-dma-irq`, `iwdg-reset`, `crc-test`, `tim2-capture`, `gpio-irq-button`,
`adc1-pot`, `adc1-dma`, `spi1-loopback`, `pwm-led-fade`, `dma-mem2mem`, `spi1-dma-tx`, `spi1-dma-irq`, `spi1-dma-loopback`, `gc9a01-quirky`.

## Add to a project

```toml
[dependencies]
hasard-ch32 = { version = "0.20.0", features = ["ch32v203c8t6", "rt", "critical-section-impl"] }
```

Common feature sets:

```toml
# async I2C/UART/EXTI/ADC/SPI on PFIC IRQs + Hasard time driver
hasard-ch32 = { version = "0.20.0", features = [
  "ch32v203c8t6", "rt", "critical-section-impl",
  "time", "time-driver",
  "i2c-irq", "uart-irq", "gpio-irq", "adc-irq", "spi-irq",
] }
```

Build:

```sh
rustup target add riscv32imac-unknown-none-elf
cargo build --release --target riscv32imac-unknown-none-elf
```

## Features

### Core
- GPIOA/B/C/D clocks + pin config; `embedded-hal 1.0` digital Input/Output.
- PFIC interrupt helpers (`interrupt::{init,enable,disable}`) and riscv-rt
  external interrupt dispatch (`rt` feature routes PFIC IRQs to `ch32-metapac`
  handlers).
- Optional `time` (`hasard-time` re-export), `time-driver` (SYSTICK 1 MHz),
  `executor-thread` (`hasard-executor` re-export), `unstable-pac`.
- `critical-section-impl` (single-hart, disables machine interrupts).

### I2C (`i2c`)
- I2C1 (PB6/PB7) and I2C2 (PB10/PB11), blocking master + async.
- Async cooperative polling by default; `i2c-irq` for PFIC IRQ-driven waits
  (I2C1_EV/ER, I2C2_EV/ER), `I2c::irq_count()`. Address NACK detection,
  cancellation/recovery. Hardware-validated (CH32V203C8T6 + SSD1306).

### UART (`uart`)
- USART1 on PA9(TX)/PA10(RX), 8 data bits, optional parity, 1/2 stop bits.
- Blocking TX/RX + async reads/writes. `uart-irq` for PFIC IRQ-driven waits.
- DMA helpers: `Uart1Tx::write_dma_blocking()`, `Uart1Rx::read_dma_blocking()`, `Uart1::duplex_dma_blocking()` (RX+TX) + async `write_dma_async`/`read_dma_async`/`duplex_dma_async` (`dma-irq`). HW-validated (blocking + IRQ async loopback, USART1 DMA1 CH4/CH5).
- Overrun/framing/noise/parity error reporting; cancel-safe async reads;
  burst-safe receive path. Hardware-validated (115200/256000, incl. LD2410C).

### EXTI GPIO (`exti`, feature `gpio-irq`)
- `ExtiInput<PORT, LINE>` async waits (`wait_for_high/low/any_edge`, etc.),
  rising/falling/both edges, EXTI lines 0..15 (EXTI0-4 + EXTI9_5 + EXTI15_10).
- Hardware-validated on CH32V203C8T6: PA0-PA5/PA9/PA10/PA15 and PB1
  (covers EXTI0-4/9_5/15_10). Pending flag cleared in handler (W1C) to avoid
  IRQ storms.

### ADC (`adc`)
- ADC1 one-shot 12-bit, channels PA0-PA7/PB0-PB1 (`Channel::from_gpio`).
- Blocking `read_raw`/`read_mv` (polling, timeout). `adc-irq` enables async
  `read_raw_async`/`read_mv_async` (EOC IRQ wake) + `irq_count()`.
- `gpio::Mode::Analog` for ADC pins. Hardware-validated on CH32V203C8T6
  (PA1 potentiometer, blocking + IRQ).

### SPI (`spi`)
- SPI1 master (PA5 SCK / PA6 MISO / PA7 MOSI) and SPI2 (PB13/14/15).
- Blocking `embedded_hal::spi::SpiBus<u8>`, mode 0-3, 8-bit MSB, software NSS,
  configurable clock divider.
- `spi-irq` enables async `embedded_hal_async::spi::SpiBus<u8>` (TXE/RXNE IRQ
  wake) + `irq_count()`, and `spi::ExclusiveDevice<BUS, CS>` (async
  `SpiDevice<u8>` wrapper for drivers like GC9A01).
- Hardware-validated: SPI1 loopback (PA7<->PA6, `tx==rx`, IRQ count increments)
  and GC9A01 240x240 (Quirky + counter) on CH32V203C8T6.

### PWM (`pwm`)
- TIM1 (advanced) and TIM2/3/4 (general purpose), 4 channels each, edge-aligned
  PWM mode 1. `pwm::PwmTim1/2/3/4::new(Config { timer_clock_hz, frequency_hz })`.
- `enable/disable`, `set_duty_percent` (0..=100), `set_duty_raw`, `max_duty()`,
  `set_pulse_us()` (50 Hz servo helper). `pwm::configure_pin()` sets AF push-pull.
- Default pins (no remap): TIM1 PA8-11, TIM2 PA0-3, TIM3 PA6/PA7/PB0/PB1, TIM4 PB6-9.
  (Remap via AFIO PCFR1 when needed, e.g. TIM2 CH1 on PA15.)
- Hardware-validated on CH32V203C8T6: TIM1_CH1 PA8 external LED fade while PA15
  onboard LED blinks in CPU loop (PWM runs in hardware).

### Watchdog (`iwdg`) + reset cause (`rcc`)
- `iwdg::Iwdg::new(prescaler,reload)` / `new_ms(ms)` (LSI ~128 kHz), `pet()` to reload. Once started it cannot be stopped.
- `rcc::enable_lsi()`, `rcc::reset_cause()` (flags incl. `iwdg`), `rcc::clear_reset_cause()`.
- Hardware-validated on CH32V203C8T6: watchdog reset detected via reset cause, board recovers into PASS blink loop.

### Timer input capture (`input_capture`)
- `CaptureTim2/3/4::new(ch, edge, Config { timer_clock_hz, tick_hz })` free-running 16-bit counter + CCR capture on CH1-4 (rising/falling). `wait_capture()`, `is_captured()`, `capture()`, `counter()`.
- Default pins (no remap): TIM2 PA0-3, TIM3 PA6/PA7/PB0/PB1, TIM4 PB6-9.
- Hardware-validated on CH32V203C8T6: TIM2_CH1 PWM 1 kHz (PA0) -> TIM3_CH1 capture (PA6) loopback, 20 periods measured within 800..1200 us.

### DMA (`dma`)
- DMA1 mem2mem blocking copies (`dma::mem2mem_copy_u8/u16/u32`) on channels CH1..CH7.
- Memory-to-peripheral/peripheral-to-memory blocking: `dma::write_u8_to_periph()`, `dma::read_u8_from_periph()`, `dma::duplex_u8()`; SPI helpers `Spi::write_dma_blocking()`, `Spi::transfer_dma_blocking()`.
- `dma-irq` feature: async DMA1 TC/TE IRQ waits (`dma::irq::{write,read}_u8_from_periph_async`, `duplex_u8_async`, `irq_count`); SPI helper `Spi::write_dma_async(buf, Dma1Channel)`; USART async DMA helpers.
- `rcc::enable_dma1()` enables the DMA1 clock. Typical CH32V203 mapping: SPI1_TX=CH3, SPI1_RX=CH2, SPI2_TX=CH5, SPI2_RX=CH4, ADC1=CH1, USART1_TX=CH4, USART1_RX=CH5, USART2_TX=CH7, USART2_RX=CH6, USART3_TX=CH2, USART3_RX=CH3.
- Hardware-validated on CH32V203C8T6: mem2mem u8/u16/u32 (CH1-3), SPI1 TX DMA1 CH3 driving GC9A01, SPI1 TX DMA1 CH3 async IRQ (`irq_count>0`), SPI1 full-duplex DMA loopback (RX CH2/TX CH3, 200 transfers), ADC1 DMA1 CH1 burst read (PA1 pot), USART1 TX DMA1 CH4 (115200), USART1 RX/TX DMA duplex loopback (CH5/CH4, blocking + IRQ async).

Not done yet (possible later):
- DMA circular mode / half-transfer (HTIF) — needed for continuous streaming (ADC ring, UART RX ring) rather than fixed-length transfers.
- Async SPI full-duplex DMA (`transfer_dma_async`) and async SPI RX DMA.
- I2C over DMA.
- DMA helpers for USART2/USART3 (same pattern as USART1).
- `read_dma_*` unitary (non-duplex) RX validated on wire (currently covered by duplex loopback).

### CRC (`crc`)

- CRC unit (Ethernet/MPEG-2 polynomial `0x04C11DB7`, init `0xFFFF_FFFF`).
- `Crc::new()`/`reset()`, `feed_u32`/`feed_u32s`/`feed_bytes`, IDR `read_idr`/`write_idr`.
- Hardware-validated on CH32V203C8T6 (`crc-test` template, PA15 blink = PASS).

## Feature flags

| Feature | Purpose |
|---|---|
| `ch32v203c8t6` (default) | Select CH32V203C8T6 metapac |
| `rt` (default) | riscv-rt + PFIC external IRQ dispatch |
| `critical-section-impl` | Single-hart critical section |
| `time` / `time-driver` | Hasard time types / SYSTICK 1 MHz driver |
| `executor-thread` | Re-export `hasard-executor` |
| `i2c-irq` | Async I2C waits via PFIC IRQ |
| `uart-irq` | Async USART1 waits via PFIC IRQ |
| `gpio-irq` | Async EXTI GPIO waits via PFIC IRQ |
| `adc-irq` | Async ADC1 EOC waits via PFIC IRQ |
| `spi-irq` | Async SPI waits via PFIC IRQ |
| `spi-irq` | Async SPI TXE/RXNE waits via PFIC IRQ |
| `unstable-pac` | Re-export `ch32-metapac` as `pac` |

`*-irq` features need `rt` (dispatch) and a global interrupt enable
(`interrupt::init()` is called by drivers that register IRQs).

## Minimal IRQ async example (I2C)

```rust,ignore
#![no_std]
#![no_main]
use hasard_ch32::{entry, gpio::{PB6, PB7}, i2c::{Config, I2c, I2c1}};

#[entry]
fn main() -> ! {
    hasard_ch32::time_driver::init();
    let mut i2c = I2c::<I2c1, PB6, PB7>::new(
        PB6::new(), PB7::new(), Config::default().frequency(100_000),
    ).unwrap();
    // with `i2c-irq`, async ops sleep until PFIC wakes them
    loop { /* run your async executor / block_on */ }
}
```

## Notes

- CH32V203 USART has no FIFO (1-byte RX buffer); read bursts promptly (see UART
  section). At 256000 baud on 8 MHz HSI there are ~312 cycles/byte.
- No QingKe atomics feature is enabled until validated on hardware.
- `interrupt::init()` is idempotent and enables machine external interrupts.

## Hardware validation (CH32V203C8T6)

- I2C1 PB6/PB7 @100 kHz: SSD1306 init/flush, 1-4 byte reads, addr NACK,
  cancel/recovery; IRQ-driven async validated (`irqs` increment).
- USART1 PA9/PA10 115200/256000 8N1 polling + IRQ; LD2410C burst receive.
- EXTI GPIO IRQ: PA0-PA5/PA9/PA10/PA15 and PB1 (EXTI0-4/9_5/15_10), edge/level
  waits, PC13 LED indicator confirmed.
- ADC1 PA1 potentiometer: raw/mV 0..4095/0..3300, blocking + async IRQ.
- SPI1 PA5/PA6/PA7: loopback MOSI<->MISO (blocking + IRQ), GC9A01 display
  (Quirky+counter, async IRQ).

## License

MIT OR Apache-2.0

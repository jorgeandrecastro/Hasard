# hasard-ch32

RISC-V HAL for WCH CH32 microcontrollers.

Part of the [Hasard](https://github.com/jorgeandrecastro/Hasard) ecosystem.
The fastest way to start is [`hasard-cli`](../hasard-cli/), which generates a
ready-to-build CH32V203C8T6 project (wiring, linker, flash script, pinned deps):

```sh
cargo install hasard-cli
hasard-cli new my-ch32 --chip ch32v203c8t6 --example ssd1306
cd my-ch32 && ./flash.sh
```

This HAL targets the exact `CH32V203C8T6` package using
[`ch32-metapac`](https://crates.io/crates/ch32-metapac) for peripheral
register access and `riscv-rt` for runtime support.

```toml
[dependencies]
hasard-ch32 = { version = "0.7.5", features = ["ch32v203c8t6", "rt"] }
```

Enable the same ecosystem integrations as the ESP32-C3 and BL61x HALs:

```toml
[dependencies]
hasard-ch32 = {
    version = "0.7.5",
    features = ["ch32v203c8t6", "rt", "time", "time-driver", "executor-thread"]
}
```

Build for the CH32V203C8T6 QingKe V4B target:

```sh
rustup target add riscv32imac-unknown-none-elf
cargo build --release \
  --target riscv32imac-unknown-none-elf \
  --features ch32v203c8t6,rt
```

Supported in this release:

- CH32V203C8T6 package selection
- GPIOA, GPIOB, GPIOC and GPIOD peripheral clocks
- GPIO input/output configuration
- `embedded-hal 1.0` GPIO input and output traits
- QingKe machine interrupt enable/disable helpers
- Optional `hasard-time` types
- Optional `hasard-executor` re-export
- Optional direct access to `ch32-metapac` through `unstable-pac`
- I2C1 and I2C2 blocking master support
- ADC1 one-shot reads (`Adc1`, PA0-PA7/PB0-PB1 channels, raw/mV): blocking polling and async EOC-IRQ (`adc-irq`, `read_raw_async`/`read_mv_async`, validated PA1 on CH32V203C8T6)
- SPI1/SPI2 master (`SpiBus<u8>`, mode 0-3, soft NSS; SPI1 PA5/PA6/PA7, SPI2 PB13/14/15): blocking + async IRQ (`spi-irq`, TXE/RXNE). SPI1 loopback validated on CH32V203C8T6 (blocking + IRQ).
- Async I2C master support with hardware-validated cooperative polling
- I2C1 pins PB6/PB7 and I2C2 pins PB10/PB11
- Optional interrupt-driven async I2C waits with `i2c-irq` (PFIC +
  riscv-rt external interrupt dispatch)
- EXTI GPIO async interrupts with `gpio-irq` (`ExtiInput`; validated on hardware CH32V203C8T6: PA0-PA5/PA9/PA10/PA15 and PB1, covers EXTI0-4/EXTI9_5/EXTI15_10)
- USART1 blocking TX/RX and cooperative async polling on PA9/PA10
- USART1 8 data bits, optional parity, one or two stop bits and validated
  baud rates (within 1 %)
- UART receive error reporting (overrun, framing, noise, parity) and
  cancel-safe async reads
- SYSTICK-backed `hasard-time` driver with `time-driver`

No QingKe atomics feature is enabled. Atomics remain excluded until they are
validated on physical hardware.

## Hasard ecosystem features

- `time`: re-exports `hasard-time` types.
- `time-driver`: initializes SYSTICK as the 1 MHz `hasard-time` clock.
- `executor-thread`: re-exports `hasard-executor`.
- `i2c-irq`: interrupt-driven async I2C waits (PFIC IRQ wakes the async
  task; `interrupt::init()` enables machine external interrupts).
- `uart-irq`: interrupt-driven async USART1 waits (PFIC IRQ wakes the async
  task).
- `gpio-irq`: interrupt-driven async EXTI GPIO waits (`ExtiInput`).

## Quickstart (async, interrupt-driven)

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
    // async I2C uses PFIC IRQs with the `i2c-irq` feature:
    // I2c::new() enables the IRQ lines and global MIE.
    loop { /* drive your async executor / block_on here */ }
}
```

Enable features: `ch32v203c8t6,rt,time,time-driver,critical-section-impl,i2c-irq`
(and `uart-irq` for interrupt-driven async USART1). Without `*-irq`, async
falls back to cooperative polling.

## Hardware validation

The CH32V203C8T6 was hardware-validated with the blocking I2C master and with
cooperative polling used by async I2C (and interrupt-driven async I2C with
`i2c-irq` on a CH32V203C8T6 + SSD1306, reporting IRQ handler entries):

- SSD1306 OLED initialization and flush at address `0x3C`
- 1-, 2-, 3- and 4-byte reads
- Address NACK detection
- Transaction cancellation/recovery

These checks use I2C1 on PB6 (SCL) and PB7 (SDA) at 100 kHz.

USART1 TX/RX polling was hardware-validated on PA9/PA10 at 115200 baud, 8N1.
Release 0.6.0 extended the UART API with parity/stop-bit configuration,
baud-rate validation, receive error reporting and cancel-safe async
read/write helpers; the baud divider logic is covered by host tests. Release
0.6.1 fixes burst reception at 256 000 baud on the 8 MHz HSI and was
hardware-validated with an LD2410C radar.

### UART notes

The CH32V203 USART has **no FIFO**: a single byte of receive buffer. At 256 000
baud on the default 8 MHz clock you have ~312 CPU cycles per byte.

- `read_blocking` / `read_async` collect a whole burst without yielding, until
  the line goes idle, then return. Do your parsing **after** the read returns,
  never between bytes.
- Overruns are reported as `Error::Overrun`. Count them instead of ignoring
  them.
- Long operations in the same loop (for example an I2C display flush, ~25 ms)
  can lose bytes arriving meanwhile. Sensors that send frames periodically are
  fine; for continuous streams use a faster clock or DMA reception.

## CH32V203C8T6 SSD1306 example

The hardware example displays text and a border on a 128x64 SSD1306 OLED:

- SCL: PB6, I2C1
- SDA: PB7, I2C1
- Address: `0x3C`
- Pull-ups: 4.7 kOhm if they are not already present on the OLED module

Build and create the raw firmware:

```sh
cd hasard-ch32/examples
cargo build --release --bin ssd1306
rust-objcopy -O binary \
  target/riscv32imac-unknown-none-elf/release/ssd1306 \
  target/riscv32imac-unknown-none-elf/release/ssd1306.bin
```

Flash it with:

```sh
wchisp probe
wchisp flash target/riscv32imac-unknown-none-elf/release/ssd1306.bin
```

See [the example README](examples/README.md) for bootloader and wiring details.

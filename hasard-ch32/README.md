# hasard-ch32

RISC-V HAL for WCH CH32 microcontrollers.

This HAL targets the exact `CH32V203C8T6` package using
[`ch32-metapac`](https://crates.io/crates/ch32-metapac) for peripheral
register access and `riscv-rt` for runtime support.

```toml
[dependencies]
hasard-ch32 = { version = "0.6.0", features = ["ch32v203c8t6", "rt"] }
```

Enable the same ecosystem integrations as the ESP32-C3 and BL61x HALs:

```toml
[dependencies]
hasard-ch32 = {
    version = "0.6.0",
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
- Async I2C master support with hardware-validated cooperative polling
- I2C1 pins PB6/PB7 and I2C2 pins PB10/PB11
- Optional interrupt-driven I2C waits with `i2c-irq` (experimental on this
  release)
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
- `i2c-irq`: interrupt-driven I2C waits.

## Hardware validation

The CH32V203C8T6 was hardware-validated with the blocking I2C master and with
cooperative polling used by async I2C:

- SSD1306 OLED initialization and flush at address `0x3C`
- 1-, 2-, 3- and 4-byte reads
- Address NACK detection
- Transaction cancellation/recovery

These checks use I2C1 on PB6 (SCL) and PB7 (SDA) at 100 kHz.

USART1 TX/RX polling was hardware-validated on PA9/PA10 at 115200 baud, 8N1.
Release 0.6.0 extends the UART API with parity/stop-bit configuration,
baud-rate validation, receive error reporting and cancel-safe async
read/write helpers; the baud divider logic is covered by host tests.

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

# hasard-ch32

RISC-V HAL for WCH CH32 microcontrollers.

The initial implementation targets the exact `CH32V203C8T6` package using
[`ch32-metapac`](https://crates.io/crates/ch32-metapac) for generated
peripheral register access and `riscv-rt` for runtime support.

```toml
[dependencies]
hasard-ch32 = { version = "0.2", features = ["ch32v203c8t6", "rt"] }
```

Enable the same ecosystem integrations as the ESP32-C3 and BL61x HALs:

```toml
[dependencies]
hasard-ch32 = {
    version = "0.2",
    features = ["ch32v203c8t6", "rt", "time", "executor-thread"]
}
```

Build for the CH32V203C8T6 QingKe V4B target:

```sh
rustup target add riscv32imac-unknown-none-elf
cargo build --release \
  --target riscv32imac-unknown-none-elf \
  --features ch32v203c8t6,rt
```

Supported in this first version:

- CH32V203C8T6 package selection
- GPIOA, GPIOB, GPIOC and GPIOD peripheral clocks
- GPIO input/output configuration
- `embedded-hal 1.0` GPIO input and output traits
- QingKe machine interrupt enable/disable helpers
- Optional `hasard-time` types
- Optional `hasard-executor` re-export
- Optional direct access to `ch32-metapac` through `unstable-pac`

No QingKe atomics feature is enabled. Atomics remain excluded until they are
validated on physical hardware.

## Hasard ecosystem features

- `time`: re-exports `hasard-time` types.
- `time-driver`: initializes SYSTICK as the 1 MHz `hasard-time` clock.
- `executor-thread`: re-exports `hasard-executor`.
- `i2c-irq`: interrupt-driven I2C waits.

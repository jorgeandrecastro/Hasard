# hazard3-esp32-c3-hal

RISC-V HAL for Espressif ESP32-C3 microcontrollers.

This crate uses the official [`esp32c3`](https://crates.io/crates/esp32c3)
Peripheral Access Crate directly. It does not fork `esp-hal` or create a
replacement PAC.

```toml
[dependencies]
hazard3-esp32-c3-hal = { version = "0.1", features = ["esp32c3", "rt"] }
```

## Blinky

The example uses GPIO8:

```sh
cargo run \
  --manifest-path hazard3-esp32-c3-hal/Cargo.toml \
  --example blinky \
  --target riscv32imc-unknown-none-elf
```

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

## Hazard3 features

The crate exposes optional integration with the shared Hazard3 runtime:

```toml
hazard3-esp32-c3-hal = {
    version = "0.1",
    features = [
        "esp32c3",
        "rt",
        "critical-section-impl",
        "time",
        "time-driver",
        "executor-thread",
    ]
}
```

- `critical-section-impl` provides the ESP32-C3 RISC-V critical section.
- `time` exposes `hazard3-time`.
- `time-driver` initializes SYSTIMER target 0 for `hazard3-time`.
- `executor-thread` enables the shared thread-mode RISC-V executor.

The time driver and network stack are separate features. `hazard3-net` is not
enabled or required until the ESP32-C3 network/ESP-NOW integration is tested.

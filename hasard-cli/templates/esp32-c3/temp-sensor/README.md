# {{project-name}}

Minimal Hasard ESP32-C3 starter: read the internal temperature sensor (TSENS).

## Wiring

None (internal sensor). The value is an uncalibrated estimate.

## Build

```sh
cargo build --release --bin temp_sensor
```

## Flash

```sh
espflash flash --monitor target/riscv32imc-unknown-none-elf/release/temp_sensor
```

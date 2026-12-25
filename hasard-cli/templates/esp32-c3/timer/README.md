# {{project-name}}

Minimal Hasard ESP32-C3 starter: TIMG0 general-purpose timer (1 MHz tick).

## Wiring

None.

## Build

```sh
cargo build --release --bin timer
```

## Flash

```sh
espflash flash --monitor target/riscv32imc-unknown-none-elf/release/timer
```

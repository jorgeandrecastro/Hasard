# {{project-name}}

Minimal Hasard ESP32-C3 starter: hardware RNG.

## Wiring

None.

## Build

```sh
cargo build --release --bin rng
```

## Flash

```sh
espflash flash --monitor target/riscv32imc-unknown-none-elf/release/rng
```

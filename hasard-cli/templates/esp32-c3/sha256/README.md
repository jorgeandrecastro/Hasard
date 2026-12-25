# {{project-name}}

Minimal Hasard ESP32-C3 starter: SHA-256 hardware accelerator (one-block).

## Wiring

None.

## Build

```sh
cargo build --release --bin sha256
```

## Flash

```sh
espflash flash --monitor target/riscv32imc-unknown-none-elf/release/sha256
```

# {{project-name}}

Starter project for the Hazard3 ESP32-C3 with an LD2410C radar and an SSD1306
display.

## Build and flash

```sh
rustup target add riscv32imc-unknown-none-elf
cargo build --release --target riscv32imc-unknown-none-elf --bin ld2410c
espflash flash --monitor target/riscv32imc-unknown-none-elf/release/ld2410c
```

The example uses UART1 GPIO 6/21 for the radar and I2C GPIO 5/4 for the
display. Adjust the pin assignments in `src/main.rs` for your wiring.

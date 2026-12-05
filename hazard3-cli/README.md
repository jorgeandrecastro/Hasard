# hazard3-cli

`hazard3-cli` creates starter projects for the Hazard3 embedded Rust ecosystem.
The first release supports the ESP32-C3 and the LD2410C radar with an SSD1306
display.

## Install

```sh
cargo install hazard3-cli
```

## Generate a project

```sh
hazard3-cli new my-radar --chip esp32-c3 --example ld2410c
cd my-radar
rustup target add riscv32imc-unknown-none-elf
cargo build --release --target riscv32imc-unknown-none-elf --bin ld2410c
espflash flash --monitor target/riscv32imc-unknown-none-elf/release/ld2410c
```

The generated project uses UART1 GPIO 6/21 for the LD2410C and I2C GPIO 5/4
for the SSD1306. Adjust the pin assignments in `src/main.rs` for your wiring.

Run `hazard3-cli new --help` to see the supported chip and example options.

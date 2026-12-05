# {{project-name}}

Display Quirky, the Hazard3 mascot, on an SSD1306 OLED with an ESP32-C3.

## Build and flash

```sh
rustup target add riscv32imc-unknown-none-elf
cargo build --release --target riscv32imc-unknown-none-elf --bin quirky
espflash flash --monitor target/riscv32imc-unknown-none-elf/release/quirky
```

Connect the SSD1306 over I2C to GPIO 5 and GPIO 4 (address `0x3C`). The
64x64 image in `assets/quirky.png` is converted to monochrome for the display;
GPIO 8 blinks while it is displayed.

Thanks for using the Hazard3 CLI!

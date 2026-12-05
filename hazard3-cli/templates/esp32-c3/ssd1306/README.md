# {{project-name}}

Minimal Hazard3 ESP32-C3 starter for an SSD1306 OLED display.

## Build and flash

```sh
rustup target add riscv32imc-unknown-none-elf
cargo build --release --target riscv32imc-unknown-none-elf --bin ssd1306
espflash flash --monitor target/riscv32imc-unknown-none-elf/release/ssd1306
```

The display shows `Hello Hazard3!!` while the ESP32-C3's GPIO 8 LED blinks.
Connect the SSD1306 over I2C to GPIO 5 and GPIO 4 (address `0x3C`).

Thanks for using the Hazard3 CLI!

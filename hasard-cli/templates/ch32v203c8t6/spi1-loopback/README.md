# {{project-name}}

Minimal Hasard CH32V203C8T6 project: SPI1 master async IRQ loopback test (no external
chip), result shown on a 128x64 SSD1306 OLED.

## Wiring

| Signal | CH32V203C8T6 |
|---|---|
| SCK | PA5 (SPI1) |
| MISO | PA6 (SPI1) |
| MOSI | PA7 (SPI1) |
| OLED VCC | 3.3 V |
| OLED GND | GND |
| OLED SCL | PB6/I2C1 |
| OLED SDA | PB7/I2C1 |

**Loopback test:** connect a jumper **PA7 (MOSI) <-> PA6 (MISO)**. Leave PA5
(SCK) unconnected.

## Expected

`tx` and `rx` show the same hex value and `ok` increments (`bad` stays 0) and `irqs` increments (SPI1 IRQ).
Remove the jumper and `bad` should increase / `rx` should differ.

## Build

```sh
rustup target add riscv32imac-unknown-none-elf
cargo build --release --bin spi1-loopback
```

## Flash

```sh
./flash.sh
```

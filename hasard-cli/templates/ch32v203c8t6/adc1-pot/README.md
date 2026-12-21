# {{project-name}}

Minimal Hasard CH32V203C8T6 project: read a potentiometer on ADC1 (PA1) with async EOC IRQ and
show raw/millivolt values (+ IRQ count) on a 128x64 SSD1306 OLED.

## Wiring

| Part | CH32V203C8T6 |
|---|---|
| Potentiometer middle | PA1 (ADC1_CH1) |
| Potentiometer side | 3.3 V |
| Potentiometer side | GND |
| OLED VCC | 3.3 V |
| OLED GND | GND |
| OLED SCL | PB6/I2C1 |
| OLED SDA | PB7/I2C1 |

Never apply more than 3.3 V to PA1. The OLED address is `0x3C`.

## Build

```sh
rustup target add riscv32imac-unknown-none-elf
cargo build --release --bin adc1-pot
```

## Flash

```sh
./flash.sh
```

# {{project-name}}

CH32V203C8T6 EXTI GPIO interrupt demo (`gpio-irq`).

A button on PA0 (pull-up, press to GND) wakes an async task via EXTI IRQ.
The SSD1306 shows the press count and EXTI IRQ count.

## Wiring

| Signal | Pin |
|---|---|
| Button | PA0 -> GND (internal pull-up) |
| SCL | PB6/I2C1 |
| SDA | PB7/I2C1 |
| OLED addr | 0x3C |

## Build / Flash

```sh
rustup target add riscv32imac-unknown-none-elf
./flash.sh
```

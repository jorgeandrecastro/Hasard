# {{project-name}}

CH32V203C8T6 async I2C SSD1306 example using **real PFIC interrupts** (`i2c-irq`).

It performs async I2C transactions, counts I2C IRQ handler entries, and shows
`I2C: OK`, `IRQs: <n>`, `IRQ: PASS >0` on the OLED when interrupts actually fired.

## Wiring

| OLED | CH32V203C8T6 |
|---|---|
| VCC | 3.3 V |
| GND | GND |
| SCL | PB6/I2C1 |
| SDA | PB7/I2C1 |

OLED address: `0x3C`.

## Build / Flash

```sh
rustup target add riscv32imac-unknown-none-elf
./flash.sh
```

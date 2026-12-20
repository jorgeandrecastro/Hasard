# {{project-name}}

CH32V203C8T6 LD2410C human-presence sensor read over **async USART1 driven by
PFIC interrupts** (`uart-irq`), displayed on an SSD1306.

It shows radar state/distances and `IRQs: <n>` (USART1 IRQ handler entries) so
you can confirm interrupts are actually firing.

## Wiring

| Device | Signal | Pin |
|---|---|---|
| LD2410C | TX -> MCU RX | PA10 / USART1_RX |
| LD2410C | RX <- MCU TX | PA9 / USART1_TX (unused here) |
| LD2410C | VCC/GND | 5V (or 3.3V per module) / GND |
| SSD1306 | SCL | PB6 / I2C1 |
| SSD1306 | SDA | PB7 / I2C1 |

UART 256000 8N1 (LD2410C default). OLED addr `0x3C`.

## Build / Flash

```sh
rustup target add riscv32imac-unknown-none-elf
./flash.sh
```

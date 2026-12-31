# {{project_name}} (Pico 2 / RP2350, PIO UART)

General PIO UART example (PIO0, 115200 8N1).

- TX: `GPIO0` (PIO), RX: `GPIO1` (PIO)
- Sends `ping N` every second on TX
- Displays RX bytes on SSD1306 (I2C0, SDA=GP4, SCL=GP5)

Test: jumper `GPIO0` -> `GPIO1` to see RX count/echo on OLED.

## Build

```bash
RISCV_RT_BASE_ISA=rv32i RISCV_RT_LLVM_ARCH_PATCH=1 cargo build --release
```

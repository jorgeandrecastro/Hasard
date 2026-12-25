# {{project_name}} (GD32VW553)

USART0 DMA RX+TX echo (async, ECLIC DMA IRQ/waker, no busy-wait).

## Wiring
- USART0 TX: `PB15` (AF8), RX: `PA8` (AF2) (CH340)
- USB serial: `/dev/ttyUSB0` 115200 8N1

## DMA mapping
- TX: CH7 / SUBPERI4. RX: CH2 / SUBPERI4. SRAM buffers only.

## Flash
```bash
# BOOT0=ON, BOOT1=OFF, RESET
TYUTOOL=1 ./flash.sh
# BOOT0=OFF, RESET to run
```
Type 4 chars -> echoes `rx:<4 chars>`.

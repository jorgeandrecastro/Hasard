# {{project_name}} (GD32VW553)

USART0 DMA RX+TX echo demo (blocking, hardware-validated mapping).

## Wiring
- USART0 TX: `PB15` (AF8), RX: `PA8` (AF2) (CH340 on GD32VW553-IOT-V2 style boards)
- USB serial: `/dev/ttyUSB0` 115200 8N1

## DMA mapping (GD32VW55x)
- USART0 TX: DMA CH7 / SUBPERI4
- USART0 RX: DMA CH2 / SUBPERI4
- Buffers must be in SRAM (DMA cannot read/write flash-resident data on this MCU).

## Flash
```bash
# BOOT0=ON, BOOT1=OFF, RESET
TYUTOOL=1 ./flash.sh
# BOOT0=OFF, RESET to run
```

Type 4 characters on the serial console; the board echoes `rx:<4 chars>`.

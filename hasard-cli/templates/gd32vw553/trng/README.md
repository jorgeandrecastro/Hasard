# {{project_name}} (GD32VW553)

Hardware TRNG demo: prints random 32-bit values over USART0.

## Wiring
- USART0 TX: `PB15` (AF8), RX: `PA8` (AF2), 115200 8N1

## Flash
```bash
# BOOT0=ON, BOOT1=OFF, RESET
TYUTOOL=1 ./flash.sh
# BOOT0=OFF, RESET to run
```

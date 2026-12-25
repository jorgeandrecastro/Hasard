# {{project_name}} (GD32VW553)

TIMER1 input-capture demo (polling). Captures rising edges on PA0 (TIMER1_CH0, AF1) and prints the counter over USART0.

## Wiring
- Signal/button: `PA0` (TIMER1_CH0 AF1) — connect a square wave or a button (mind pull-up/down)
- USART0 TX: `PB15` (AF8), RX: `PA8` (AF2), 115200 8N1

## Flash
```bash
# BOOT0=ON, BOOT1=OFF, RESET
TYUTOOL=1 ./flash.sh
# BOOT0=OFF, RESET to run
```

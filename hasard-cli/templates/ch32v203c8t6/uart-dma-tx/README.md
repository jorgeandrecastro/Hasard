# {{project_name}} (CH32V203C8T6)

USART1 TX over DMA1 (blocking) demo.

Validated on CH32V203C8T6 hardware (2026-12-22): 20 DMA TX bursts sent on USART1 (DMA1 CH4), received on serial console.

## Wiring
- USART1: `PA9` = TX, `PA10` = RX (default, no remap).
- Onboard LED `PA15` (active-low). Optional external LED on `PA8`.

## Serial monitor (WCH-Link or USB-UART)
If your probe exposes the UART (or via a 3.3V USB-UART adapter: `PA9 -> RX`, `GND -> GND`):
```bash
ls /dev/ttyACM* /dev/ttyUSB* 2>/dev/null
stty -F /dev/ttyACM0 115200 raw -echo && cat /dev/ttyACM0
```
Expected:
```text
Hello from CH32 DMA USART!
...
```

## Result
- OK: PA15+PA8 blink together and the message is printed 20 times.
- Error: PA15 off, PA8 double-blink.

## Flash
```bash
./flash.sh
```

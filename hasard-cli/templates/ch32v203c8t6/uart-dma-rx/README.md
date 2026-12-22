# {{project_name}} (CH32V203C8T6)

USART1 DMA loopback demo: TX via DMA1 CH4 and RX via DMA1 CH5 (blocking duplex).

## Wiring
- **Required jumper:** `PA9 (TX)` <-> `PA10 (RX)` (loopback).
- Onboard LED `PA15` (active-low). Optional external LED on `PA8`.

## What it does
Sends `DMA-RX-OK-CH32!` 10 times using DMA TX+RX simultaneously, verifies received bytes match.
Then prints `UART DMA RX OK` (or FAIL) on the serial console.

## Serial monitor (optional, to see the OK/FAIL line)
```bash
ls /dev/ttyACM* /dev/ttyUSB* 2>/dev/null
stty -F /dev/ttyACM0 115200 raw -echo && cat /dev/ttyACM0
```

## Result
- OK: PA15+PA8 blink together and `UART DMA RX OK` is printed.
- FAIL: PA15 off, PA8 double-blink and `UART DMA RX FAIL` is printed.

## Flash
```bash
./flash.sh
```

# {{project_name}} (CH32V203C8T6)

USART1 DMA IRQ (async) loopback demo: TX DMA1 CH4 + RX DMA1 CH5 via `dma-irq`.

## Wiring
- **Required jumper:** `PA9 (TX)` <-> `PA10 (RX)` (loopback).
- Onboard LED `PA15` (active-low). Optional external LED on `PA8`.

## What it does
Sends `DMA-IRQ-OK-CH32` 10 times using async DMA TX+RX (IRQ-driven), verifies match, checks DMA IRQ count > 0.
Then prints `UART DMA IRQ OK` (or FAIL).

## Result
- OK: PA15+PA8 blink together and `UART DMA IRQ OK` is printed.
- FAIL: PA15 off, PA8 double-blink.

## Flash
```bash
./flash.sh
```

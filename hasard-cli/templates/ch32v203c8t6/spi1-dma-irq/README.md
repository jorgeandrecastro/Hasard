# {{project_name}} (CH32V203C8T6)

SPI1 TX over DMA1 (IRQ/async) demo.

Validated on CH32V203C8T6 hardware (2026-12-22): SPI1 TX DMA1 CH3 completes via DMA TC IRQ (`irq_count > 0`), LEDs blink.

## What it does
- Sends 50x 32-byte bursts with `Spi::write_dma_async()` (DMA1 CH3, SPI1_TX) — DMA completion is IRQ-driven.
- Boot: 2 quick blinks (PA15+PA8). Then PA15 blinks N times (DMA IRQ count, capped 10). Then PA15+PA8 heartbeat = success.

## Wiring
- SPI1: PA5=SCK, PA6=MISO, PA7=MOSI. Optional loopback PA7<->PA6.
- Onboard LED `PA15` (active-low). Optional external LED on `PA8` via ~330 ohm to GND.

## Flash
```bash
./flash.sh
```

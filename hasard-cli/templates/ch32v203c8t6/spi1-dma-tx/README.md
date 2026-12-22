# {{project_name}} (CH32V203C8T6)

SPI1 TX over DMA1 (blocking) demo.

Validated on CH32V203C8T6 hardware (2026-12-22): SPI1 TX DMA1 CH3 transfers complete and drive GC9A01 display / SPI loopback setup.

## What it does
- Configures SPI1 master (PA5=SCK, PA6=MISO, PA7=MOSI).
- Sends repeated 32-byte bursts with `Spi::write_dma_blocking()` using DMA1 CH3 (SPI1_TX).
- PA15 (onboard LED, active-low): blinks when transfers complete OK.
- PA8 (external LED, optional): blinks opposite to PA15.

## Wiring
- SPI1: PA5=SCK, PA6=MISO, PA7=MOSI (default remap).
- Optional loopback: jumper PA7 (MOSI) <-> PA6 (MISO).
- Onboard LED on `PA15` (active-low on this board).
- Optional: `PA8` -> resistor (~330 ohm) -> LED -> GND.
- Flash via WCHISP (USB bootloader).

## Flash
```bash
./flash.sh
```

# {{project_name}} (CH32V203C8T6)

DMA1 memory-to-memory copy demo (u8/u16/u32) with LED status.

Validated on CH32V203C8T6 hardware (2026-12-22): DMA1 CH1/CH2/CH3 mem2mem copies verified correct.

## What it does
- Runs DMA1 mem2mem copies and verifies results:
  - CH1: `u8[64]`
  - CH2: `u16[16]`
  - CH3: `u32[8]`
- PA15 (onboard LED, active-low): blinks when all DMA checks pass; stays off on failure.
- PA8 (external LED, optional): blinks opposite to PA15.

## Wiring
- Onboard LED on `PA15` (active-low on this board).
- Optional: `PA8` -> resistor (~330 ohm) -> LED -> GND.
- Flash via WCHISP (USB bootloader).

## Flash
```bash
./flash.sh
```

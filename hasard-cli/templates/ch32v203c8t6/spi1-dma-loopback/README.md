# {{project_name}} (CH32V203C8T6)

SPI1 full-duplex DMA loopback demo (TX CH3 + RX CH2).

Validated on CH32V203C8T6 hardware (2026-12-22): 200 full-duplex DMA transfers, `rx == tx` OK (PA7<->PA6 jumper).

## Wiring
- SPI1: PA5=SCK, PA6=MISO, PA7=MOSI.
- Loopback jumper: PA7 (MOSI) <-> PA6 (MISO).
- Onboard LED `PA15` (active-low). Optional external LED on `PA8`.

## Result
- Boot: 2 quick blinks.
- OK: PA15+PA8 blink together continuously.
- Wiring/phase1 fail: PA8 very fast blink.
- DMA mismatch: PA8 double-blink + pause. DMA error: PA15 fast blink.

## Flash
```bash
./flash.sh
```

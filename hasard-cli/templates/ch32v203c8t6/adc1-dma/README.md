# {{project_name}} (CH32V203C8T6)

ADC1 + DMA1 burst read demo (PA1 potentiometer).

Validated on CH32V203C8T6 hardware (2026-12-22): DMA1 CH1 reads ADC1 regular conversions (16 samples) OK; blink rate follows PA1 voltage.

## Wiring
- Potentiometer (3.3V only, never 5V):
  - one end -> `GND`
  - middle (wiper) -> `PA1` (ADC1 CH1)
  - other end -> `3.3V`
- Quick test without pot: `PA1 -> GND` (slow blink) or `PA1 -> 3.3V` (fast blink).
- Onboard LED `PA15` (active-low). Optional external LED on `PA8` (330 ohm to GND).

## Result
- OK: PA15 + PA8 blink together; speed changes with PA1 voltage.
- Error: PA15 off, PA8 double-blink.

## Flash
```bash
./flash.sh
```

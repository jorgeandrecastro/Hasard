# {{project_name}} (CH32V203C8T6)

TIM input capture demo (measures PWM period).

## Wiring
- **Required jumper:** `PA0` (TIM2_CH1 PWM, 1 kHz 50%) <-> `PA6` (TIM3_CH1 capture input).
- Onboard LED `PA15` (active-low). Optional external LED on `PA8`.

## What it does
Generates 1 kHz PWM on TIM2_CH1 (PA0), captures rising edges on TIM3_CH1 (PA6, 1 us ticks) and checks 20 periods are within 800..1200 us.

## Result
- OK: PA15+PA8 blink together.
- FAIL: PA15 off, PA8 double-blink.

## Flash
```bash
./flash.sh
```

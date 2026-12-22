# {{project_name}} (CH32V203C8T6)

TIM1 PWM hardware fade on PA8 + PA15 LED blink (CPU loop), proving PWM is asynchronous.

Validated on CH32V203C8T6 hardware (2026-12-22): PA8 external LED fades smoothly while PA15 onboard LED blinks.

## Wiring
- `PA8` (TIM1_CH1, default remap) -> resistor (~330 ohm) -> LED anode, LED cathode -> GND
- Onboard LED on `PA15` (active-low on this board) is blinked by CPU
- WCH-Link SWD for flashing/logs as usual

Notes:
- TIM1 is an advanced timer; the driver sets BDTR.MOE automatically.
- PWM is 1 kHz edge-aligned (mode 1). The fade is done by changing duty in software; the waveform itself is hardware-generated.
- SWJ is configured to SWD-only to free PA15 (keeps SWD working).

## Flash
```bash
./flash.sh
```

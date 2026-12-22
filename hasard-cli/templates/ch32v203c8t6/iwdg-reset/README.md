# {{project_name}} (CH32V203C8T6)

IWDG (independent watchdog) demo.

## What it does
- First boot: reads reset cause (not IWDG), starts IWDG (~1s), pets it 5 times (slow blink), then stops petting.
- IWDG resets the MCU.
- Second boot: detects `IWDG` reset cause -> fast double-blink = PASS.

## Result
- PASS: after ~1-2s the board resets and PA15/PA8 do a fast double-blink repeatedly.
- FAIL: it stays in slow blink forever (watchdog didn't reset) or LEDs stay solid on.

## Flash
```bash
./flash.sh
```

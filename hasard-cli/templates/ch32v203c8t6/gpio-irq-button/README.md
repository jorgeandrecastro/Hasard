# CH32V203C8T6 BOOT button IRQ + LED blink (SSD1306)

Async EXTI IRQ demo for CH32V203C8T6, modeled after the BL616 BOOT-button IRQ example:
press BOOT once -> IRQ fires, counter increments, onboard LED blinks.

## Default (like BL616 BOOT)

- Button: **PB8 / BOOT0** (active-high, internal pull-down), EXTI8 (EXTI9_5). One press = +1.
- LED: `PC13` (active-low).
- OLED: `PB6` SCL / `PB7` SDA, addr `0x3C`.

## If it doesn't count on your board

On some CH32V203 packages BOOT0 is a dedicated strap pin (not readable as GPIO at runtime),
and the onboard LED may not be on PC13. No external button needed to diagnose:
1. Set `SCAN_PINS = true` in `src/main.rs` and flash.
2. Press the button you want to use; the OLED shows live levels (PA0/PA8/PB8/PB2/PC13) — the value that changes is your button pin.
3. Set `BTN_PORT/BTN_LINE/BTN_PULL_UP/BTN_ACTIVE_LOW` (and `LED_*` / `LED_ENABLED`) to match, set `SCAN_PINS=false`, rebuild.

All of these are constants at the top of `src/main.rs`.

## Flash

```sh
cd gpio-irq-button
./flash.sh
```

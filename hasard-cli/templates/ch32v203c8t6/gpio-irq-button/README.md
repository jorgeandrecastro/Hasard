# CH32V203C8T6 EXTI button IRQ + LED + SSD1306

**EXTI IRQ** example (async, `gpio-irq`) on CH32V203C8T6: pressing the button
triggers an EXTI interrupt, increments `n`, shows `irqs` (EXTI IRQ count) on
the OLED, and blinks the onboard LED (if present).

## Wiring (default)

- 3-pin switch/button: **middle -> PA0**, **one side -> GND**, third pin unused (3.3V).
- `PA0` = button (active low, internal pull-up), EXTI line 0 / port A — configurable.
- `PC13` = onboard LED (active-low) — configurable (`LED_ENABLED/LED_PORT/LED_PIN/LED_ACTIVE_LOW`).
- `PB6` = I2C1 SCL (SSD1306), remap = 0
- `PB7` = I2C1 SDA (SSD1306), remap = 0
- `3.3V` / `GND` to the OLED

> Note: on some CH32V203 boards, `BOOT0` is a strap pin (not a reliable runtime
> GPIO) and the onboard LED varies by board (PC13 active-low confirmed on the
> tested board). Use PA0 (or another GPIO) and adjust `LED_*`.
> If `irqs` stays at 0, the EXTI line/port does not match the button.

## Flash

```sh
cd gpio-irq-button
./flash.sh
```

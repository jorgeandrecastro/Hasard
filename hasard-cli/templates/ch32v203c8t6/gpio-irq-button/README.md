# CH32V203C8T6 BOOT/KEY IRQ + LED blink (SSD1306)

Async EXTI IRQ demo for CH32V203C8T6. Shows EXTI IRQ count on SSD1306 and toggles an onboard LED.

## Important (this board)

- **BOOT0 is a strap pin** (sampled at reset). On some CH32V203 boards/packages it is multiplexed with PB8 and/or not readable as a normal GPIO during run, so **pressing BOOT0 may never generate a GPIO/EXTI IRQ**. If you have no other user button, use an external button wired to a GPIO (e.g. PA0 -> GND, pull-up).
- **Onboard LED is not confirmed** on all CH32V203C8T6 PCBs. Set `LED_ENABLED/LED_PORT/LED_PIN/LED_ACTIVE_LOW` in `src/main.rs` (or set `LED_ENABLED=false`).
- OLED I2C address is configurable (`OLED_ADDR`, default `0x3C`).

## Find the right pins (scan mode)

Set `SCAN_PINS = true` in `src/main.rs`, flash, then press the button: the OLED shows live levels for PA0/PA8/PB8/PB2/PC13. The pin that changes is your button; set `BTN_PORT/BTN_LINE/BTN_PULL_UP/BTN_ACTIVE_LOW` accordingly, set `SCAN_PINS=false`, rebuild.

## Default config

- Button: `PA0` (active-low, internal pull-up), EXTI0
- LED: `PC13` (active-low)
- I2C1: `PB6` SCL / `PB7` SDA

## Wiring

- Button: `PA0` to GND (or onboard KEY) — no external pull-up needed
- LED: onboard `PC13` (or external LED+resistor)
- OLED: PB6=SCL, PB7=SDA, 3.3V, GND

## Flash

```sh
cd gpio-irq-button
./flash.sh
```

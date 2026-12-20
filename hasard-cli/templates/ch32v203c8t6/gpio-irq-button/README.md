# CH32V203C8T6 BOOT/KEY IRQ + LED blink (SSD1306)

Async EXTI IRQ demo on a CH32V203C8T6 board (no external button needed): the onboard
**BOOT/KEY** button (PA0, active-low) triggers EXTI interrupts, a counter is shown on the
OLED, and the onboard LED (PC13) blinks on every press.

## Wiring

- `PA0` = onboard `BOOT`/`KEY` button (active-low, internal pull-up) — no wiring
- `PC13` = onboard LED (active-low) — no wiring
- `PB6` = I2C1 SCL (SSD1306), remap = 0
- `PB7` = I2C1 SDA (SSD1306), remap = 0
- `3.3V` and `GND` to the OLED

> If your board's BOOT button is on `PB8` (active-high) instead of PA0, use
> `ExtiInput::<1, 8>::new(gpio::PB8::new(), Pull::Down, exti::Edge::Both)` and wait for high/low.

## Behavior

- Press BOOT/KEY: `n` increments, `IRQs` shows EXTI0 interrupts, onboard LED turns on.
- Release: LED turns off.
- If `IRQs` stays at 0, the interrupt path is not firing.

## Flash

```sh
cd gpio-irq-button
./flash.sh
```

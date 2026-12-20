# CH32V203C8T6 BOOT0 button IRQ + LED blink (SSD1306)

Async EXTI IRQ demo on a CH32V203C8T6 board (no external button needed): the onboard
**BOOT0** button (PB8, active-high) triggers EXTI interrupts, a counter is shown on the
OLED, and the onboard LED (PC13) blinks on every press.

## Wiring

- `PB8 / BOOT0` = onboard BOOT0 button (active-high, internal pull-down) — no wiring
- `PC13` = onboard LED (active-low) — no wiring
- `PB6` = I2C1 SCL (SSD1306), remap = 0
- `PB7` = I2C1 SDA (SSD1306), remap = 0
- `3.3V` and `GND` to the OLED

> If your board's user button is on PA0 (active-low) instead of BOOT0/PB8, change to
> `ExtiInput::<0, 0>::new(gpio::PA0::new(), Pull::Up, exti::Edge::Falling)` and read PA0.

## Behavior

- Press (and release) BOOT0: `n` increments once per press, `IRQs` shows EXTI interrupts,
  and the onboard LED lights while pressed.
- OLED shows `PRESSED`/`RELEASED` and the IRQ/press counters.
- If `IRQs` stays at 0, the interrupt path is not firing.

## Flash

```sh
cd gpio-irq-button
./flash.sh
```

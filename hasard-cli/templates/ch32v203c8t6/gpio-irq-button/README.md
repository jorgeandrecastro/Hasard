# CH32V203C8T6 bouton (GPIO) + LED + SSD1306

Exemple bouton sur CH32V203C8T6 (style simple, polling GPIO) : affiche l'état sur OLED
et incrémente un compteur à chaque appui. Fait aussi clignoter la LED onboard (si présente).

## Câblage (défaut)

- Interrupteur/bouton 3 pattes : **milieu -> PA0**, **un côté -> GND**, 3e patte libre (3.3V).
- `PA0` = bouton (actif bas, pull-up interne) — configurable (`BTN_PORT/BTN_LINE/BTN_ACTIVE_LOW`).
- `PC13` = LED onboard (active-low) — configurable (`LED_ENABLED/LED_PORT/LED_PIN/LED_ACTIVE_LOW`).
- `PB6` = I2C1 SCL (SSD1306), remap = 0
- `PB7` = I2C1 SDA (SSD1306), remap = 0
- `3.3V` / `GND` vers l'OLED

> Note : sur certaines cartes CH32V203, `BOOT0` est une broche strap (pas un GPIO runtime
> fiable) et la LED n'est pas confirmée. Utilise PA0 (ou un autre GPIO) et règle `LED_*`.

## Flash

```sh
cd gpio-irq-button
./flash.sh
```

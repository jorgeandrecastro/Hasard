# CH32V203C8T6 EXTI IRQ bouton + LED + SSD1306

Exemple **EXTI IRQ** (async, `gpio-irq`) sur CH32V203C8T6 : un appui sur le bouton
déclenche une interruption EXTI, incrémente `n`, affiche `irqs` (nombre d'IRQ EXTI) sur
l'OLED, et fait clignoter la LED onboard (si présente).

## Câblage (défaut)

- Interrupteur/bouton 3 pattes : **milieu -> PA0**, **un côté -> GND**, 3e patte libre (3.3V).
- `PA0` = bouton (actif bas, pull-up interne), EXTI ligne 0 / port A — configurable.
- `PC13` = LED onboard (active-low) — configurable (`LED_ENABLED/LED_PORT/LED_PIN/LED_ACTIVE_LOW`).
- `PB6` = I2C1 SCL (SSD1306), remap = 0
- `PB7` = I2C1 SDA (SSD1306), remap = 0
- `3.3V` / `GND` vers l'OLED

> Note : sur certaines cartes CH32V203, `BOOT0` est une broche strap (pas un GPIO runtime
> fiable) et la LED onboard varie selon la carte (PC13 active-low confirmée sur la carte testée). Utilise PA0 (ou un autre GPIO) et règle `LED_*`.
> Si `irqs` reste à 0, la ligne/port EXTI ne correspond pas au bouton.

## Flash

```sh
cd gpio-irq-button
./flash.sh
```

# {{project-name}}

Template BL616 natif (sans SDK/FreeRTOS) : `hasard-rtos` + `hasard-time::Timer` async (`.await`) + OLED SSD1306 + LED.

## Ce que ça valide (HW)
- `hasard-time::Timer::after_millis().await` sur driver temps `hasard-rtos` (tick 10ms, tick-hz-100, wakes drainés au tick)
- Mini `block_on` pollé dans une tâche RTOS (pas d’executor `hasard-executor` dédié intégré)
- 3 tâches préemptives `hasard-rtos` + `Mutex` + `now_ms()/now_ticks()`
- GPIO12 LED + I2C0 (GPIO14=SCL GPIO11=SDA) OLED `0x3C`

Affichage OLED : `ASYNC TIMER` / compteur async / compteur jobs / heartbeat + ms.

## Build / flash
```sh
BL_SDK_BASE=/home/drew0670/projets/bouffalo_sdk PORT=/dev/ttyUSB0 ./flash.sh
```
Séquence BOOT : maintenir BOOT, tap RESET, relâcher BOOT, puis Entrée au prompt.

## Limites
- `hasard-rtos` WIP (pas de suppression de task, stacks fixes). Runtime exclusif (pas `time-driver/_clic/i2c-irq` HAL simultanés).
- Intégration async minimale (poll dans une tâche RTOS) ; pas d’executor `hasard-executor` thread-mode dédié RTOS.
- WiFi non supportée sur `native-rtos` (init RF/PHY/IRQ propriétaire). Pour WiFi : `sdk-c/sdk-rtos`.
- `objcopy -O binary` doit exclure `SHAREDRAM/.bss/.uninit/.heap/.stack` (déjà fait par `flash.sh`).

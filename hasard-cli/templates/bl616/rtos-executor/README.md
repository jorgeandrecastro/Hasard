# {{project-name}}

Template BL616 natif (sans SDK/FreeRTOS) : `hasard-executor` (raw) tournant dans une tâche `hasard-rtos` + `hasard-time::Timer` async + OLED/LED.

## Ce que ça valide (HW)
- `hasard-executor` raw dans une tâche RTOS (pender custom -> `hasard_rtos::task_notify`, boucle `poll()` + `task_wait_notification()`)
- Task async `#[hasard_executor::task]` avec `Timer::after_millis().await` (driver temps `hasard-rtos` tick-hz-100, wakes drainés au tick)
- 3 tâches `hasard-rtos` préemptives + `now_ms()/now_ticks()`
- GPIO12 LED + I2C0 (GPIO14=SCL GPIO11=SDA) OLED `0x3C`

Affichage OLED : `RTOS EXEC` / compteur async / heartbeat + ms.

## Build / flash
```sh
BL_SDK_BASE=/home/drew0670/projets/bouffalo_sdk PORT=/dev/ttyUSB0 ./flash.sh
```
Séquence BOOT : maintenir BOOT, tap RESET, relâcher BOOT, puis Entrée au prompt.

## Limites
- `hasard-rtos` WIP (pas de suppression de task, stacks fixes). Runtime exclusif (pas `time-driver/_clic/i2c-irq` HAL simultanés).
- Intégration executor minimale (executor raw dans une tâche RTOS) ; pas d’intégrateur thread-mode dédié.
- WiFi non supportée sur `native-rtos` (init RF/PHY/IRQ propriétaire). Pour WiFi : `sdk-c/sdk-rtos`.

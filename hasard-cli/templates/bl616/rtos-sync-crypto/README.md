# {{project-name}}

Template BL616 natif (sans SDK/FreeRTOS) : `hasard-rtos` + `hasard-sync` + crypto HAL (TRNG + SHA-256 SEC_ENG) + OLED SSD1306 + LED.

## Ce que ça valide (HW)
- 3 tâches préemptives (`hasard-rtos`, tick 10ms CLIC/TIMER0)
- `hasard-sync::signal::Signal` (producteur crypto -> UI)
- `Mutex` RTOS partagé
- `hasard-bl61x-hal::trng::Trng` + `sha::Sha` (SEC_ENG) sous scheduler
- `now_ms()/now_ticks()` (time driver RTOS)
- GPIO12 LED + I2C0 (GPIO14=SCL GPIO11=SDA) OLED `0x3C`

Affichage OLED : `SYNC CRYPTO` / SHA count / TRNG count / compteur mutex / échantillon TRNG / heartbeat+ms.

## Build / flash
```sh
BL_SDK_BASE=/home/drew0670/projets/bouffalo_sdk PORT=/dev/ttyUSB0 ./flash.sh
```
Séquence BOOT : maintenir BOOT, tap RESET, relâcher BOOT, puis Entrée au prompt.

## Limites
- `hasard-rtos` WIP (pas de suppression de task, stacks fixes). Runtime exclusif (pas `time-driver/_clic/i2c-irq` HAL simultanés).
- WiFi non supportée sur `native-rtos` (init RF/PHY/IRQ propriétaire). Pour WiFi : `sdk-c/sdk-rtos`.
- `objcopy -O binary` doit exclure `SHAREDRAM/.bss/.uninit/.heap/.stack` (déjà fait par `flash.sh`).

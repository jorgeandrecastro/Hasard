# {{project-name}}

Native BL616 template (no SDK/FreeRTOS): `hasard-rtos` + `hasard-sync` + crypto HAL (TRNG + SHA-256 SEC_ENG) + SSD1306 OLED + LED.

## What it validates (HW)
- 3 preemptive tasks (`hasard-rtos`, 10 ms CLIC/TIMER0 tick)
- `hasard-sync::signal::Signal` (crypto producer -> UI)
- Shared RTOS `Mutex`
- `hasard-bl61x-hal::trng::Trng` + `sha::Sha` (SEC_ENG) under the scheduler
- `now_ms()/now_ticks()` (RTOS time driver)
- GPIO12 LED + I2C0 (GPIO14=SCL GPIO11=SDA) OLED `0x3C`

OLED display: `SYNC CRYPTO` / SHA count / TRNG count / mutex counter / TRNG sample / heartbeat+ms.

## Build / flash
```sh
BL_SDK_BASE=/home/drew0670/projets/bouffalo_sdk PORT=/dev/ttyUSB0 ./flash.sh
```
BOOT sequence: hold BOOT, tap RESET, release BOOT, then press Enter at the prompt.

## Limits
- `hasard-rtos` is WIP (no task deletion, fixed stacks). Exclusive runtime (no simultaneous `time-driver/_clic/i2c-irq` HAL drivers).
- WiFi is not supported on `native-rtos` (proprietary RF/PHY/IRQ init). For WiFi use `sdk-c/sdk-rtos`.
- `objcopy -O binary` must exclude `SHAREDRAM/.bss/.uninit/.heap/.stack` (already handled by `flash.sh`).

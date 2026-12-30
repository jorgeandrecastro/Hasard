# {{project-name}}

Native BL616 template (no SDK/FreeRTOS): `hasard-rtos` + async `hasard-time::Timer` (`.await`) + SSD1306 OLED + LED.

## What it validates (HW)
- `hasard-time::Timer::after_millis().await` on the `hasard-rtos` time driver (10 ms tick, tick-hz-100, wakeups drained on each tick)
- Minimal `block_on` polled from an RTOS task (no dedicated `hasard-executor` thread-mode integration)
- 3 preemptive `hasard-rtos` tasks + `Mutex` + `now_ms()/now_ticks()`
- GPIO12 LED + I2C0 (GPIO14=SCL GPIO11=SDA) OLED `0x3C`

OLED display: `ASYNC TIMER` / async counter / job counter / heartbeat + ms.

## Build / flash
```sh
BL_SDK_BASE=/home/drew0670/projets/bouffalo_sdk PORT=/dev/ttyUSB0 ./flash.sh
```
BOOT sequence: hold BOOT, tap RESET, release BOOT, then press Enter at the prompt.

## Limits
- `hasard-rtos` is WIP (no task deletion, fixed stacks). Exclusive runtime (no simultaneous `time-driver/_clic/i2c-irq` HAL drivers).
- Minimal async integration (polled inside an RTOS task); no dedicated thread-mode `hasard-executor` integration.
- WiFi is not supported on `native-rtos` (proprietary RF/PHY/IRQ init). For WiFi use `sdk-c/sdk-rtos`.
- `objcopy -O binary` must exclude `SHAREDRAM/.bss/.uninit/.heap/.stack` (already handled by `flash.sh`).

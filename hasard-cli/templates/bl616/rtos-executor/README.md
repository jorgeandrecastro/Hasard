# {{project-name}}

Native BL616 template (no SDK/FreeRTOS): raw `hasard-executor` running in a `hasard-rtos` task + async `hasard-time::Timer` + OLED/LED.

## What it validates (HW)
- Raw `hasard-executor` in an RTOS task (custom waker -> `hasard_rtos::task_notify`, `poll()` loop + `task_wait_notification()`)
- `#[hasard_executor::task]` async task with `Timer::after_millis().await` (`hasard-rtos` time driver, tick-hz-100, wakeups drained on each tick)
- 3 preemptive `hasard-rtos` tasks + `now_ms()/now_ticks()`
- GPIO12 LED + I2C0 (GPIO14=SCL GPIO11=SDA) OLED `0x3C`

OLED display: `RTOS EXEC` / async counter / heartbeat + ms.

## Build / flash
```sh
BL_SDK_BASE=/home/drew0670/projets/bouffalo_sdk PORT=/dev/ttyUSB0 ./flash.sh
```
BOOT sequence: hold BOOT, tap RESET, release BOOT, then press Enter at the prompt.

## Limits
- `hasard-rtos` is WIP (no task deletion, fixed stacks). Exclusive runtime (no simultaneous `time-driver/_clic/i2c-irq` HAL drivers).
- Minimal executor integration (raw executor inside an RTOS task); no dedicated thread-mode integration.
- WiFi is not supported on `native-rtos` (proprietary RF/PHY/IRQ init). For WiFi use `sdk-c/sdk-rtos`.

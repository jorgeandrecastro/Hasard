# {{project-name}}

Native `hasard-rtos` smoke test for BL616/BL618 (no SDK/FreeRTOS). Validates preemptive scheduling + Hasard HAL integration on real hardware.

## What it shows (HW-validated pattern)
- `hasard-rtos` preemptive tasks (tick TIMER0_CH0 / CLIC line 52, 10ms)
- Shared counter protected by `hasard-rtos::Mutex`
- Monotonic time via `hasard-rtos::now_ms()/now_ticks()` (`time` feature)
- SSD1306 OLED (I2C0 GPIO14=SCL GPIO11=SDA, addr 0x3C) + LED blink GPIO12

OLED: `HASARD RTOS`, counter (increments every 500ms), time (0.1s units), heartbeat + moving dot. LED GPIO12 blinks.

## Current limits (important)
- `hasard-rtos` is WIP (no dynamic task deletion, fixed 8KiB stacks).
- Exclusive runtime: do **not** enable HAL `_clic` / `time-driver` / `i2c-irq` with this RTOS (it owns `mtvec`/CLIC/timer).
- **WiFi is not supported on `native-rtos` yet**. WiFi bring-up on BL61x needs proprietary RF/PHY/platform init + real MAC/WIFI IRQ wiring. Use `hasard-bl61x-wifi` feature `sdk-c/sdk-rtos` (SDK FreeRTOS path) for WiFi.

## Build / Flash
```sh
BL_SDK_BASE=/path/to/bouffalo_sdk PORT=/dev/ttyUSB0 ./flash.sh
```
Flash uses Bouffalo SDK `BLFlashCommand`. If ROM bootloader handshake fails, hold BOOT while resetting, then press Enter at the prompt.

# {{project-name}}

BL616 FreeRTOS + SSD1306 counter example (Hasard).

Uses `hasard-bl61x-rtos-ffi` (FreeRTOS bring-up compiled from Bouffalo SDK sources) and a Rust FreeRTOS task.

## Notes

- RTOS/executor model: this example runs under **FreeRTOS** (`vTaskStartScheduler` + a Rust task). It does **not** use `hasard-executor` / `hasard-time-driver`.
- Display: uses blocking I2C writes (GPIO14 SCL, GPIO11 SDA, addr `0x3C`). It updates only the counter line (no full-screen clear per frame) to avoid visible blinking.
- `hasard-ssd1306` is the async Hasard driver used by the non-RTOS `ssd1306-counter` template; this RTOS template keeps a small blocking draw path instead.

## Wiring
- SCL: GPIO14
- SDA: GPIO11
- VCC: 3V3
- GND: GND
- OLED addr: 0x3C

## Build / Flash
Requires Bouffalo SDK (for FreeRTOS/headers used by `hasard-bl61x-rtos-ffi`).

```bash
# from this project directory
PORT=/dev/ttyUSB0 BL_SDK_BASE=/path/to/bouffalo_sdk ./flash.sh
```

If `hasard-cli` is outdated: `cargo install hasard-cli --force`.

# {{project-name}}

BL616 FreeRTOS + SSD1306 counter example (Hasard).

Uses `hasard-bl61x-rtos-ffi` (FreeRTOS bring-up compiled from Bouffalo SDK sources) and a Rust FreeRTOS task.

## Wiring
- SCL: GPIO14
- SDA: GPIO11
- VCC: 3V3
- GND: GND
- OLED addr: 0x3C

## Build / Flash
Requires Bouffalo SDK (for FreeRTOS/headers used by `hasard-bl61x-rtos-ffi`).
```bash
BL_SDK_BASE=/path/to/bouffalo_sdk ./flash.sh
```

# {{project-name}} (BL616 WiFi v1, SDK + Rust)

**A single BL616 board + a single SSD1306**. Nothing else (no second board, no UART
needed). WiFi/IP status is shown on the display, like the `quirky` examples.

- WiFi/lwIP: Bouffalo SDK runtime (FreeRTOS is the only scheduler).
- Your Rust code: `src/app.rs` (FreeRTOS task).

Hardware:
- BL616 (BL616DK/Ai-M62)
- SSD1306 I2C 128x64, addr `0x3C`, 3V3/GND
- `SCL=GPIO14`, `SDA=GPIO11`

## Build (local)

```bash
export BL_SDK_BASE=/path/to/bouffalo_sdk
export WIFI_SSID="your-ssid"
export WIFI_PASS="your-pass"
export PATH="/path/to/riscv64-unknown-elf/bin:$PATH"
./build.sh
```

## Flash

Put the board into bootloader mode (hold BOOT at reset), then:

```bash
COMX=/dev/ttyUSB0 ./build.sh flash
```

Return to normal boot (reset without BOOT). The screen shows `booting -> connecting -> GOT IP + IP`.

## Where to put your code

- `src/app.rs`: Rust logic (reads `super::wifi_status()`, displays via `hasard_oled_set_line`).
- `c_main.c`: SDK WiFi + OLED init (edit only if needed).
- `build.sh`: builds the Rust `staticlib` then links it into the SDK `wifi_sta` example.

## Notes

- WiFi credentials are read from `WIFI_SSID`/`WIFI_PASS` (or `ssid`/`pass`) at build time; do not hardcode them.
- v1 = 1 scheduler (SDK FreeRTOS). No `hasard-executor`/smoltcp in this binary.
- Hardware validation: STA connection + GOT_IP confirmed on BL616.

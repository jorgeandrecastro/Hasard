# {{project-name}} (BL616 WiFi v1, SDK + Rust)

**1 seule carte BL616 + 1 seul SSD1306**. Rien d'autre (pas de 2e carte, pas d'UART à brancher). Le statut WiFi/IP s'affiche sur l'écran, comme les exemples `quirky`.

- WiFi/lwIP: runtime Bouffalo SDK (FreeRTOS = seul scheduler).
- Ton code Rust: `src/app.rs` (tâche FreeRTOS).

Matériel:
- BL616 (BL616DK/Ai-M62)
- SSD1306 I2C 128x64, addr `0x3C`, 3V3/GND
- `SCL=GPIO14`, `SDA=GPIO11`

## Build (local)

```bash
export BL_SDK_BASE=/path/to/bouffalo_sdk
export WIFI_SSID="ton-ssid"
export WIFI_PASS="ton-pass"
export PATH="/path/to/riscv64-unknown-elf/bin:$PATH"
./build.sh
```

## Flash

Mettre la carte en bootloader (BOOT tenu au reset), puis:

```bash
COMX=/dev/ttyUSB0 ./build.sh flash
```

Remettre en boot normal (reset sans BOOT). L'écran affiche `booting -> connecting -> GOT IP + IP`.

## Où mettre ton code

- `src/app.rs` : logique Rust (lit `super::wifi_status()`, affiche via `hasard_oled_set_line`).
- `c_main.c` : init SDK WiFi + OLED (à modifier seulement si besoin).
- `build.sh` : build `staticlib` Rust puis link dans l'exemple SDK `wifi_sta`.

## Notes

- Clés WiFi lues depuis `WIFI_SSID`/`WIFI_PASS` (ou `ssid`/`pass`) au build ; ne pas hardcoder.
- v1 = 1 scheduler (FreeRTOS SDK). Pas de `hasard-executor`/smoltcp dans ce binaire.
- Validation HW: connexion STA + GOT_IP confirmée sur BL616.

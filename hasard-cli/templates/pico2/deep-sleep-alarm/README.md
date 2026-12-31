# {{project_name}} (Pico 2 / RP2350, deep sleep / POWMAN dormant, alarm only)

Minimal RP2350 deep-sleep example using POWMAN switched-core power-down with
an AON timer wake only (no GPIO wake armed).

- boots and reads last switched-core wake source
- LED marker: 1 blink = reset/other, 3 = AON alarm wake
- shows debug info on SSD1306 (I2C0, SDA=GP4, SCL=GP5): raw/decoded wake source, timer/pwrup flags
- programs AON timer alarm (LPOSC, dormant wake) for 8 seconds
- enters dormant (switched core powers down; SRAM retained by default)

Wake restarts execution (boot flow), it does not resume after `go_dormant()`.

## Build / flash

```bash
./flash.sh
```

Notes:
- Requires `--features rp235xa`.
- For dormant wake from AON timer, the timer must use LPOSC.
- Experimental: functional smoke-tested, not current-measured.

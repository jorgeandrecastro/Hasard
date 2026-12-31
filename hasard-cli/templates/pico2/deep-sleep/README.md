# {{project_name}} (Pico 2 / RP2350, deep sleep / POWMAN dormant)

Minimal RP2350 deep-sleep example using POWMAN switched-core power-down.

- boots and reads last switched-core wake source
- LED marker: 1 blink = reset/other, 2 = GPIO wake, 3 = AON alarm wake
- shows debug info on SSD1306 (I2C0, SDA=GP4, SCL=GP5): raw/decoded wake source, `current_pwrup_req`, GPIO14 level
- configures GPIO wake on `GPIO14` (pull-up, falling edge, POWMAN slot 0)
- programs AON timer alarm (LPOSC, dormant wake) for 5 seconds
- enters dormant (switched core powers down; SRAM retained by default)

Wake restarts execution (boot flow), it does not resume after `go_dormant()`.

## Build / flash

```bash
./flash.sh
```

Or manually:

```bash
cargo build
probe-rs download --chip RP235x --protocol swd target/riscv32imac-unknown-none-elf/debug/{{project_name}}
```

## GPIO wake test

`GPIO14` is configured as wake source (pull-up, falling edge). To wake early,
momentarily connect `GPIO14` to `GND` during dormant sleep. After reboot the
OLED/LED should show the GPIO wake marker (2 blinks), then re-enter dormant.

Wake mode note: this template uses level-low wake and waits for GPIO14 release
before arming it. Edge-low wake only triggers on a falling transition (holding
GPIO14 low before dormant entry will not create an edge).

Notes:
- Requires `--features rp235xa`.
- For dormant wake from AON timer, the timer must use LPOSC.
- Current draw is not measured here; validate with hardware power measurement.

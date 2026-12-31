# {{project_name}} (Pico 2 / RP2350, deep sleep / POWMAN dormant)

Minimal RP2350 deep-sleep example using POWMAN switched-core power-down.

- boots and reads last switched-core wake source
- LED boot marker: 1 blink = reset/other, 2 = GPIO wake, 3 = AON alarm wake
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
momentarily connect `GPIO14` to `GND` during dormant sleep. The next boot should
show the GPIO wake marker (2 blinks), then re-enter dormant.

Notes:
- Requires `--features rp235xa`.
- For dormant wake from AON timer, the timer must use LPOSC.
- Current draw is not measured here; validate with hardware power measurement.

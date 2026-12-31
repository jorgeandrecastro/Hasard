# {{project_name}} (Pico 2 / RP2350, deep sleep / POWMAN dormant)

Minimal RP2350 deep-sleep example using POWMAN switched-core power-down.

- boots, logs wake source
- blinks LED once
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

Notes:
- Requires `--features rp235xa`.
- For dormant wake from AON timer, the timer must use LPOSC.
- Current draw is not measured here; validate with hardware power measurement.

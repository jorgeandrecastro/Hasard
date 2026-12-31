# {{project-name}}

Pico 2 (RP2350, Hazard3 RISC-V) low-power idle smoke test.

This template enables `hasard-rp` feature `low-power-idle` (opt-in). The thread
executor idles with standard RISC-V `WFI` while preserving wakeups.

## What to observe

- Onboard LED (`PIN_25`) blinks every 1 second (80 ms on).
- SSD1306 shows `tick: N` incrementing regularly.
- The counter updates from both a timer tick and a same-core software wake
  (`Signal`), validating low-power idle wake paths.

## Wiring (OLED SSD1306 I2C)

- SDA: GPIO4
- SCL: GPIO5
- VCC: 3V3
- GND: GND

## Build / flash

```sh
./flash.sh
```

Or manually:

```sh
cargo build --release
picotool uf2 convert target/riscv32imac-unknown-none-elf/release/{{project-name}} -t elf app.uf2 --family rp2350-riscv
picotool load -f app.uf2
```

## Limitation

- LED + OLED smoke test (no current probe/oscilloscope).
- `WFI` power reduction is expected but not measured by this template.

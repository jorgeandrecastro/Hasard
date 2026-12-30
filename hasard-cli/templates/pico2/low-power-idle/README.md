# {{project-name}}

Pico 2 (RP2350, Hazard3 RISC-V) low-power idle smoke test.

This template enables `hasard-rp` feature `low-power-idle` (opt-in). The thread
executor idles with standard RISC-V `WFI` instead of Hazard3 `h3.block`.

## What to observe

- Onboard LED (`PIN_25`) blinks every 1 second (80 ms on).
- The blink must stay regular: timer wakeups still work while idling.

## Limitation

- This is a LED-only smoke test (no OLED, no current probe/oscilloscope).
- `WFI` power reduction is expected but not measured by this template.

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

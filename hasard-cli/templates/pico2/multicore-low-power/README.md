# {{project-name}}

Pico 2 (RP2350, Hazard3 RISC-V) multicore + low-power idle smoke test.

This template runs two thread executors (one per core) with `hasard-rp`
`low-power-idle` enabled:

- Core 0: onboard LED (`PIN_25`) heartbeat every 1 s.
- Core 1: SSD1306 OLED updates every 500 ms and shows both core tick counters.

## Wiring (OLED SSD1306 I2C)

- SDA: GPIO4
- SCL: GPIO5
- VCC: 3V3
- GND: GND

## What to observe

- LED blinks regularly (core 0 alive).
- OLED shows `c0` and `c1` counters increasing (both cores alive).
- Both executors idle in low-power mode between timer wakeups.

## Build / flash

```sh
./flash.sh
```

## Limitation

- LED + OLED smoke test only (no current probe/oscilloscope).
- Keep tasks local to each core executor (no cross-core wake into a thread executor).

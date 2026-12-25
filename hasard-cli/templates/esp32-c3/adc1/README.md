# {{project-name}}

Minimal Hasard ESP32-C3 starter: read a potentiometer on ADC1 (GPIO0) and print
the raw value and a nominal millivolt estimate.

`read_mv` is an uncalibrated linear estimate (11 dB attenuation, nominal
2600 mV full scale) — the raw 12-bit value is exact.

## Wiring

| Part | ESP32-C3 |
|---|---|
| Potentiometer middle (wiper) | GPIO0 |
| Potentiometer side | 3.3 V |
| Potentiometer side | GND |

Never apply more than 3.3 V to GPIO0. The on-board LED on GPIO8 blinks on each
reading.

## Build

```sh
cargo build --release --bin adc1
```

## Flash

```sh
espflash flash --monitor target/riscv32imc-unknown-none-elf/release/adc1
```

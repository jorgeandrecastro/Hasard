# {{project-name}}

Minimal Hasard ESP32-C3 starter: LEDC PWM fade on GPIO8 (onboard LED).

## Wiring

| Part | ESP32-C3 |
|---|---|
| LED anode (or onboard LED) | GPIO8 |
| LED cathode | GND (through resistor for an external LED) |

The ESP32-C3-DevKit onboard LED is on GPIO8 (active-low on some boards; the PWM
duty still visibly fades).

## Build

```sh
cargo build --release --bin pwm_led
```

## Flash

```sh
espflash flash --monitor target/riscv32imc-unknown-none-elf/release/pwm_led
```

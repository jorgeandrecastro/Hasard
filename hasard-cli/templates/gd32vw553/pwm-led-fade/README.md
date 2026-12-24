# {{project-name}}

TIMER1 PWM fade on a GD32VW553: an external LED on PA2 breathes
(duty cycle ramps 0→100→0 % at 1 kHz PWM).

## Wiring

The onboard LED (PC13) has no timer alternate function, so the PWM
output needs an external LED:

| LED | GD32VW553 |
|---|---|
| anode (+) via ~330 Ω resistor | PA2 (TIMER1_CH2, AF1) |
| cathode (−) | GND |

## Build

```sh
rustup target add riscv32imafc-unknown-none-elf
cargo build --release --bin pwm-led-fade
```

## Flash

```sh
# switches BOOT0=ON / BOOT1=OFF + RESET, then:
TYUTOOL=1 ./flash.sh
# switches BOOT0=OFF + RESET
# direct form:
tyutool write -d gd32vw553 -f target/riscv32imafc-unknown-none-elf/release/pwm-led-fade.bin -p /dev/ttyUSB0
```

Thanks for using the Hasard CLI!

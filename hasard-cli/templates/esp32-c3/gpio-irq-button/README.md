# {{project-name}}

Minimal Hasard ESP32-C3 starter: async GPIO IRQ on the BOOT button (GPIO9).

## Wiring

| Part | ESP32-C3 |
|---|---|
| BOOT button | GPIO9 (onboard, active-low) |

No external wiring needed.

## Build

```sh
cargo build --release --bin gpio_irq_button
```

## Flash

```sh
espflash flash --monitor target/riscv32imc-unknown-none-elf/release/gpio_irq_button
```

# {{project-name}}

CH32V203C8T6 + GC9A01 240x240 round LCD (SPI1, async IRQ) showing Quirky + a
counter, with the onboard LED blinking.

## Wiring

| GC9A01 | CH32V203C8T6 |
|---|---|
| SCL / SCLK | PA5 (SPI1 SCK) |
| SDA / MOSI | PA7 (SPI1 MOSI) |
| CS | PA4 |
| DC | PA3 |
| RST | PA2 |
| VCC | 3.3 V |
| GND | GND |
| BLK | 3.3 V (or a GPIO) |

LED: PA15 (active-low, blinks with the counter). AFIO SWJ is set to free PA15 (SWD kept). Adjust `LED_PORT/LED_PIN/LED_ACTIVE_LOW` for your board.

## Build

```sh
rustup target add riscv32imac-unknown-none-elf
cargo build --release --bin gc9a01-quirky
```

## Flash

```sh
./flash.sh
```

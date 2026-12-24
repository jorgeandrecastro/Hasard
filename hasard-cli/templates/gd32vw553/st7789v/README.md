# {{project-name}}

GD32VW553 + ST7789V 240x320 TFT (SPI0) showing Quirky + a counter, with
the onboard LED blinking.

## Wiring

| ST7789V module | GD32VW553 |
|---|---|
| SCL / SCLK | PA5 (SPI0 SCK, AF5) |
| SDA / MOSI | PA7 (SPI0 MOSI, AF5) |
| CS | PA4 (GPIO, manual chip select) |
| DC | PB0 (GPIO) |
| RES / RST | PB11 (GPIO) |
| VCC | 3.3 V |
| GND | GND |
| BLK / LED | 3.3 V (or a GPIO) |

LED: PC13 onboard (GD32VW553-IOT-V2 style boards), blinking with the
counter. Change the CS/DC/RST/LED pins in `src/main.rs` if your board
wires the display differently. MISO/PA6 is not used by the display.

## Build

```sh
rustup target add riscv32imafc-unknown-none-elf
cargo build --release --bin st7789v
```

## Flash

Same paths as the `quirky` templates (GDLink drive copy, OpenOCD, or
UART ISP via CH340 + tyutool):

```sh
# switches BOOT0=ON / BOOT1=OFF + RESET, then:
TYUTOOL=1 ./flash.sh
# switches BOOT0=OFF + RESET
# direct form:
tyutool write -d gd32vw553 -f target/riscv32imafc-unknown-none-elf/release/st7789v.bin -p /dev/ttyUSB0
```

## Board bring-up assumptions

Hardware-validated on a GD32VW553-IOT-V2 style board: Quirky cycles on
the TFT, the counter increments and the onboard LED blinks. The SPI
driver (in the HAL) and the pin choices follow the GD32VW55x SPL SPI
example (PA5/PA6/PA7 AF5); CS/DC/RST above are example wiring — adapt
the three `Pin` conversions in `src/main.rs` to your board. SPI runs at
8 MHz (the maximum with the 16 MHz reset input clock); BLK must be
powered (3.3 V) for the backlight.

Thanks for using the Hasard CLI!

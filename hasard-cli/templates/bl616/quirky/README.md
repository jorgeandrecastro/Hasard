# {{project-name}}

Displays Quirky, the Hasard mascot, on a 128x64 SSD1306 OLED with a Bouffalo
Lab BL616.

## Wiring

| OLED | BL616 |
|---|---|
| VCC | 3.3 V |
| GND | GND |
| SCL | GPIO14/I2C0 |
| SDA | GPIO11/I2C0 |

The OLED address is `0x3C`. Add external 2.2 kOhm - 4.7 kOhm pull-ups on SCL
and SDA if the module does not already provide them.

## Build

```sh
rustup target add riscv32imafc-unknown-none-elf
cargo build --release --bin quirky
```

## Board bring-up

This is a compile-checked integration example, not a directly flashable
firmware. A BL616 application needs a board startup that configures the system
clock and XCLK, and a Bouffalo-compatible image header and flash layout. The
generated ELF starts at the `0xA0000000` XIP flash address and does not include
that header.

The example assumes:

- XCLK/XTAL = 40 MHz. Change `XTAL_HZ` in `src/main.rs` if your board uses a
  different crystal.
- I2C0 on GPIO14 (SCL) and GPIO11 (SDA), as on the BL616DK.
- No CLIC runtime: the Hasard time driver is polling-only and this project runs
  the OLED future with a small blocking executor.

`src/main.rs` configures TIMER0 from XTAL/40 for a 1 MHz Hasard tick, enables
the timer clock in GLB, and extends the 32-bit counter to 64 bits in software.
`hasard-ssd1306` uses that tick for its 200 ms power-on delay.

Thanks for using the Hasard CLI!

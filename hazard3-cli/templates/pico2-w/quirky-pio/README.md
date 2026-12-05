# Quirky PIO on Pico 2 W

Displays the bundled Quirky sprite on a 240x320 ST7789V display driven by a
PIO state machine (no hardware SPI peripheral), and blinks the Pico 2 W onboard
LED using the CYW43 wireless chip. This example requires a Pico 2 W, not a
Pico 2: their onboard LEDs are wired differently.

The display and the CYW43 share PIO0: the CYW43 bus uses state machine 0 and
the display uses state machine 1. The display SCK and MOSI pins are generated
by PIO (`hazard3_rp::pio_programs::st7789v`), so they can be moved to any other
free GPIO; `DC`, `CS` and `RESET` are plain GPIOs.

| ST7789V | Pico 2 W |
|---|---|
| VDD | 3.3V |
| GND | GND |
| SCL / SCK | GP18 |
| SDA / MOSI | GP19 |
| DC | GP16 |
| RESET | GP17 |
| CS | GP20 |
| Backlight | 3.3V, according to the display module |

Use a 3.3V-compatible display. This example assumes a 240x320 panel with no
coordinate offsets and SPI mode 0 at 10 MHz. The PIO driver is experimental and
has not been validated on all panels; if colours look wrong, adjust the
`DisplayConfig` (`madctl` for RGB/BGR order, `invert` for inversion).

```sh
rustup target add riscv32imac-unknown-none-elf
./flash.sh
```

Install Rust and Cargo, the RISC-V target above, and
[picotool](https://github.com/raspberrypi/picotool) before running the script.
It requires Bash and `sudo`; `sudo` may prompt for your password. Connect the
Pico 2 W in BOOTSEL mode before flashing. The script builds the firmware,
creates `quirky_pio.uf2`, then flashes and starts it using picotool.

Alternatively, build with `cargo build --release` and use `cargo run --release`
with `elf2uf2-rs` installed. The `cyw43-setup` dependency supplies CYW43 firmware;
review its firmware license before redistribution.
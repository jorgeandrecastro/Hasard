# Quirky on Pico 2 W

Displays the bundled Quirky sprite on a 240x320 ST7789V SPI display and blinks
the Pico 2 W onboard LED using the CYW43 wireless chip. This example requires a
Pico 2 W, not a Pico 2: their onboard LEDs are wired differently.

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
coordinate offsets and SPI mode 0 at 10 MHz.

```sh
rustup target add riscv32imac-unknown-none-elf
./flash.sh
```

Install Rust and Cargo, the RISC-V target above, and
[picotool](https://github.com/raspberrypi/picotool) before running the script.
It requires Bash and `sudo`; `sudo` may prompt for your password. Connect the
Pico 2 W in BOOTSEL mode before flashing. The script builds the firmware,
creates `quirky.uf2`, then flashes and starts it using picotool.

Alternatively, build with `cargo build --release` and use `cargo run --release`
with `elf2uf2-rs` installed. The `cyw43-setup` dependency supplies CYW43 firmware;
review its firmware license before redistribution.

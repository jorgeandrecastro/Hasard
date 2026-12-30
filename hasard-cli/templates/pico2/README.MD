# Quirky on Pico 2 (SSD1306 I2C display)

Displays the bundled Quirky sprite on a **128x64 SSD1306 OLED over I2C** and
blinks the onboard LED (GP25). This project is for a **Pico 2**, not a Pico 2 W:
on a Pico 2 W the LED is connected to the CYW43 chip and GP25 will not turn it
on.

| SSD1306 | Pico 2 |
|---|---|
| VCC | 3.3V (pin 36) |
| GND | GND (pin 38) |
| SDA | GP4 (pin 6) |
| SCL | GP5 (pin 7) |

Use a 3.3V-compatible display. The project assumes a 128x64 SSD1306 at I2C
address `0x3C`, with I2C0 at 400 kHz (drop back to 100 kHz if you have issues).

```sh
rustup target add riscv32imac-unknown-none-elf
./flash.sh
```

Install Rust and Cargo, the RISC-V target above, and
[picotool](https://github.com/raspberrypi/picotool) before running the script.
It requires Bash and `sudo`. Put the Pico 2 in BOOTSEL mode before flashing.
The script builds the firmware, creates `quirky.uf2`, flashes it, and starts it
with picotool.

You can also build with `cargo build --release` and use `cargo run --release`
with `elf2uf2-rs` installed.

## Troubleshooting

- **Blank screen**: check the SDA/SCL wiring and pull-up resistors.
- **Address**: some modules use `0x3D` instead of `0x3C`.
- **Missing image**: `assets/quirky.png` must exist and be 64x64 pixels.
- **LED stays off**: make sure it is a Pico 2 and not a Pico 2 W.

## Differences from the original example

- Removed `hasard-cyw43`, `hasard-cyw43-pio`, `cyw43-setup` (and therefore the
  CYW43 firmware and its associated license), `hasard-st7789v`, and
  `embedded-hal-bus`.
- Replaced the ST7789V SPI display (240x320) with an I2C SSD1306 (128x64).
- LED driven directly on GP25.

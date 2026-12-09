# hasard-cli

`hasard-cli` creates starter projects for the Hasard embedded Rust ecosystem.
It currently supports the ESP32-C3 with an LD2410C radar, SSD1306 display,
GC9A01 round SPI display, a standalone SSD1306 starter, or a Quirky mascot
sprite on the SSD1306. It also supports a Pico 2 with an SSD1306 and a Pico 2 W
with an ST7789V using hardware SPI or PIO, plus the CH32V203C8T6 with SSD1306.

## Generate the CH32V203C8T6 SSD1306 project

```sh
hasard-cli new my-ch32-display --chip ch32v203c8t6 --example ssd1306
cd my-ch32-display
./flash.sh
```

The generated project uses I2C1 on PB6 (SCL) and PB7 (SDA), address `0x3C`.
`flash.sh` builds the RISC-V ELF, creates the raw `.bin`, and flashes the board
with `wchisp` in bootloader mode.

If `wchisp` returns `Operation timed out`, the USB bootloader is detected but
is not responding to commands. Put the board in BOOT/bootloader mode, press
RESET, keep BOOT asserted while RESET is released, reconnect if necessary, and
retry `./flash.sh`. Use a direct USB 2.0 port/cable and close other CH32
flashing tools.

## Version 0.9.1

All templates use the current Hasard patch releases: `hasard-rp` 0.9.1,
`hasard-cyw43` 0.7.2, `hasard-cyw43-pio` 0.9.1,
`hasard-esp32-c3-hal` 0.4.0, `hasard-executor` 0.4.2, and
`hasard-time` 0.5.2. These versions are available on crates.io.

This release adds the ESP32-C3 `gc9a01` template for GC9A01 round SPI displays
and updates generated templates to `hasard-esp32-c3-hal` 0.4.0.

## Install

```sh
cargo install hasard-cli
```

## Help and Quirky

```sh
hasard-cli help
hasard-cli help new
hasard-cli quirky
```

`quirky` displays the mascot and a message in the terminal.

## Generate the LD2410C project

```sh
hasard-cli new my-radar --chip esp32-c3 --example ld2410c
cd my-radar
rustup target add riscv32imc-unknown-none-elf
cargo build --release --target riscv32imc-unknown-none-elf --bin ld2410c
espflash flash --monitor target/riscv32imc-unknown-none-elf/release/ld2410c
```

The generated project uses UART1 GPIO 6/21 for the LD2410C and I2C GPIO 5/4
for the SSD1306. Adjust the pin assignments in `src/main.rs` for your wiring.

## Generate the SSD1306 project

```sh
hasard-cli new my-display --chip esp32-c3 --example ssd1306
cd my-display
rustup target add riscv32imc-unknown-none-elf
cargo build --release --target riscv32imc-unknown-none-elf --bin ssd1306
espflash flash --monitor target/riscv32imc-unknown-none-elf/release/ssd1306
```

The starter displays `Hello Hasard` while the ESP32-C3's GPIO 8 LED blinks.
Connect the SSD1306 over I2C to GPIO 5 and GPIO 4 (address `0x3C`).

## Generate the GC9A01 display project

```sh
hasard-cli new my-gc9a01 --chip esp32-c3 --example gc9a01
cd my-gc9a01
rustup target add riscv32imc-unknown-none-elf
cargo build --release --target riscv32imc-unknown-none-elf --bin gc9a01
espflash flash --monitor target/riscv32imc-unknown-none-elf/release/gc9a01
```

Generated `README.md` contains the GC9A01 wiring. Defaults: `SCL` GPIO2,
`SDA` GPIO3, `CS` GPIO8, `DC` GPIO9, `RST` GPIO10; no `MISO`, `BL`, or `BLK`
pin is required if not present. SPI mode 0, MSB first; `VCC` according to
module datasheet. Adjust pins in `src/gc9a01.rs`.

## Generate the Quirky sprite project

```sh
hasard-cli new my-quirky --chip esp32-c3 --example quirky
cd my-quirky
rustup target add riscv32imc-unknown-none-elf
cargo build --release --target riscv32imc-unknown-none-elf --bin quirky
espflash flash --monitor target/riscv32imc-unknown-none-elf/release/quirky
```

The starter displays Quirky on an SSD1306 connected over I2C to GPIO 5 and
GPIO 4 (address `0x3C`). GPIO 8 blinks while the sprite is displayed.

## Generate the Pico 2 SSD1306 Quirky project

```sh
hasard-cli new my-pico2 --chip pico2 --example quirky
cd my-pico2
rustup target add riscv32imac-unknown-none-elf
./flash.sh
```

The starter displays Quirky on a 128x64 SSD1306 at I2C address `0x3C` and
blinks the Pico 2 onboard GP25 LED:

| SSD1306 | Pico 2 |
|---|---|
| VCC | 3.3V (pin 36) |
| GND | GND (pin 38) |
| SDA | GP4 (pin 6) |
| SCL | GP5 (pin 7) |

Use a 3.3V-compatible display. Flashing requires Bash, `picotool` and `sudo`;
connect the board in BOOTSEL mode. See the generated README for prerequisites.

## Generate the Pico 2 W Quirky project

```sh
hasard-cli new my-quirky --chip pico2-w --example quirky
cd my-quirky
rustup target add riscv32imac-unknown-none-elf
cargo build --release
```

The starter displays Quirky on an ST7789V and blinks the Pico 2 W onboard LED.
Its `flash.sh` builds and flashes the firmware with `picotool` and `sudo`.
See the generated README for prerequisites, wiring and flashing instructions.

## Generate the Pico 2 W Quirky PIO project

```sh
hasard-cli new my-quirky-pio --chip pico2-w --example quirky-pio
cd my-quirky-pio
rustup target add riscv32imac-unknown-none-elf
./flash.sh
```

This experimental variant drives the ST7789V with PIO instead of hardware SPI
and blinks the Pico 2 W onboard LED. Flashing requires Bash, `picotool` and
`sudo`; connect the board in BOOTSEL mode. See the generated README for wiring
and panel configuration.

Run `hasard-cli new --help` to see the supported chip and example options.

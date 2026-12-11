# {{project-name}}

Minimal Hasard CH32V203C8T6 project for an LM75A temperature sensor with a
128x64 SSD1306 OLED display.

## Wiring

| Device | Signal | CH32V203C8T6 | Address |
|---|---|---|---|
| OLED | VCC | 3.3 V | |
| OLED | GND | GND | |
| OLED | SCL | PB6/I2C1 | `0x3C` |
| OLED | SDA | PB7/I2C1 | |
| LM75A | VCC | 3.3 V | |
| LM75A | GND | GND | |
| LM75A | SCL | PB6/I2C1 | `0x48` |
| LM75A | SDA | PB7/I2C1 | |
| LM75A | A0/A1/A2 | GND | `0x48` |

Both devices share the same I2C bus. The LM75A address is `0x48` when
`A0`/`A1`/`A2` are tied low; other combinations select `0x48..=0x4F` (see
`hasard_lm75a::Address`). The `OS` output is open-drain and is not used by
this example: leave it unconnected or add a pull-up if you plan to read it.

Add 4.7 kOhm pull-ups if they are not present on the modules.

## Behavior

On boot, the firmware initializes the OLED once and shows a `booting...`
screen. This proves the MCU and display are running even if the sensor is not
connected yet.

The firmware keeps the OLED and the sensor on a shared asynchronous I2C bus
(`I2cDevice`). The SSD1306 driver keeps a 1 KiB framebuffer in RAM: each update
is drawn into that framebuffer and flushed once, while the display itself is
never re-initialized. This avoids blanking and flicker between measurements.
The sensor is initialized once and re-initialized only after a failed read.

Each second, the firmware reads the LM75A, displays the temperature (0.125 °C
resolution) and updates a counter at the bottom of the screen:

- a moving `updates:` counter means the firmware loop is alive;
- `LM75A absent / check wiring` means the sensor did not answer on I2C
  (wiring, power, pull-ups or `A0`/`A1`/`A2` address); the firmware keeps
  retrying.

## Build

```sh
rustup target add riscv32imac-unknown-none-elf
cargo build --release --bin lm75a
rust-objcopy -O binary \
  target/riscv32imac-unknown-none-elf/release/lm75a \
  target/riscv32imac-unknown-none-elf/release/lm75a.bin
```

## Flash

Put the board in bootloader mode, connect it, then run:

```sh
./flash.sh
```

If the screen stays black after flashing, press RESET or power-cycle the
board: `wchisp` resets it, but some boards stay in the bootloader.

If flashing stops with `Operation timed out`, the card is visible to USB but
the bootloader did not answer. Put it in BOOT/bootloader mode, press RESET,
keep BOOT asserted while RESET is released, reconnect only if needed, and
retry `./flash.sh`. Use a direct USB 2.0 port/cable and close other WCHISP or
CH32 flashing tools first.

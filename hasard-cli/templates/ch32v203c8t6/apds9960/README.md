# {{project-name}}

Minimal Hasard CH32V203C8T6 project for an APDS-9960 ambient light, RGB and
proximity sensor with a 128x64 SSD1306 OLED display.

## Wiring

| Device | Signal | CH32V203C8T6 | Address |
|---|---|---|---|
| OLED | VCC | 3.3 V | |
| OLED | GND | GND | |
| OLED | SCL | PB6/I2C1 | `0x3C` |
| OLED | SDA | PB7/I2C1 | |
| APDS-9960 | VCC | 3.3 V | |
| APDS-9960 | GND | GND | |
| APDS-9960 | SCL | PB6/I2C1 | `0x39` |
| APDS-9960 | SDA | PB7/I2C1 | |
| APDS-9960 | VL | 3.3 V | |

Both devices share the same I2C bus. The APDS-9960 address is fixed at
`0x39`. `VL` powers the infrared LED and must be tied to 3.3 V; without it the
proximity channel stays near zero. `INT` is an open-drain output and is not
used by this example: leave it unconnected or add a pull-up if you plan to
read it.

Modules sold as "APDS-9930 RGB / gesture" usually carry an APDS-9960. Add
4.7 kOhm pull-ups if they are not present on the modules.

## Behavior

On boot, the firmware initializes the OLED once and shows a `booting...`
screen. This proves the MCU and display are running even if the sensor is not
connected yet.

The firmware keeps the OLED and the sensor on a shared asynchronous I2C bus
(`I2cDevice`). The SSD1306 driver keeps a 1 KiB framebuffer in RAM: each update
is drawn into that framebuffer and flushed once, while the display itself is
never re-initialized. This avoids blanking and flicker between measurements.
The sensor is initialized once and re-initialized only after a failed read.

Each second, the firmware enables the color and proximity engines, waits for
the first conversions, then displays:

- `Light:` the clear (unfiltered) channel, an ambient light intensity count;
- `RGB:` the red, green and blue channels normalized to 0-255;
- `Prox:` the proximity count (0 = far, 255 = very close);
- `upd:` a counter proving the firmware loop is alive.

`APDS9960 absent` means the sensor did not answer on I2C or returned an
unknown device ID (wiring, power, pull-ups or `VL`); the firmware keeps
retrying. The next line shows the identifier read on the bus: `I2C: no
answer` means the sensor did not acknowledge its address, `ID 0x39 APDS9930`
and `ID 0x29 APDS9900` identify older parts sometimes sold in place of an
APDS-9960 (they have no RGB or gesture engine), and `ID: 0xNN` is an unknown
identifier (an APDS-9960 reports `0xAB`, `0x9C` or `0xA8`). A 3.3 V-only
module powered from 5 V can be damaged: use 3.3 V on VCC and VL unless the
breakout has its own regulator.

## Build

```sh
rustup target add riscv32imac-unknown-none-elf
cargo build --release --bin apds9960
rust-objcopy -O binary \
  target/riscv32imac-unknown-none-elf/release/apds9960 \
  target/riscv32imac-unknown-none-elf/release/apds9960.bin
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

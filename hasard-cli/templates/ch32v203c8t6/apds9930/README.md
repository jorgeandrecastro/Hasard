# {{project-name}}

Minimal Hasard CH32V203C8T6 project for an APDS-9930 ambient light and
proximity sensor with a 128x64 SSD1306 OLED display.

## Wiring

| Device | Signal | CH32V203C8T6 | Address |
|---|---|---|---|
| OLED | VCC | 3.3 V | |
| OLED | GND | GND | |
| OLED | SCL | PB6/I2C1 | `0x3C` |
| OLED | SDA | PB7/I2C1 | |
| APDS-9930 | VCC | 3.3 V | |
| APDS-9930 | GND | GND | |
| APDS-9930 | SCL | PB6/I2C1 | `0x39` |
| APDS-9930 | SDA | PB7/I2C1 | |
| APDS-9930 | VL | 3.3 V | |

Both devices share the same I2C bus. The APDS-9930 address is fixed at
`0x39`. `VL` powers the infrared LED and must be tied to 3.3 V; without it the
proximity channel stays near zero. `INT` is an open-drain output and is not
used by this example: leave it unconnected or add a pull-up if you plan to
read it.

Modules sold as "APDS-9960 RGB / gesture" often contain an APDS-9930: the
APDS-9930 has ambient light and proximity only, without RGB color channels or
a gesture engine. Add 4.7 kOhm pull-ups if they are not present on the
modules.

## Behavior

On boot, the firmware initializes the OLED once and shows a `booting...`
screen. This proves the MCU and display are running even if the sensor is not
connected yet.

The firmware keeps the OLED and the sensor on a shared asynchronous I2C bus
(`I2cDevice`). The SSD1306 driver keeps a 1 KiB framebuffer in RAM: each update
is drawn into that framebuffer and flushed once, while the display itself is
never re-initialized. This avoids blanking and flicker between measurements.
The sensor is initialized once and re-initialized only after a failed read.

Each second, the firmware enables the ambient light and proximity engines and
polls the status register until both first conversions are valid (up to about
half a second), then displays:

- `Light:` the Ch0 channel (visible + infrared), an ambient light count;
- `IR:` the Ch1 channel (infrared only), useful to subtract the IR part;
- `Prox:` the 16-bit proximity count (0 = far, larger = closer);
- `upd:` a counter proving the firmware loop is alive.

`APDS9930 no data` means the sensor answered but no measurement became ready
in time; the firmware retries on the next cycle. `APDS9930 absent` means the
sensor did not answer on I2C or did not accept the initialization (wiring,
power, pull-ups or `VL`); the firmware keeps retrying.
The next line shows the identifier read on the bus: `I2C: no answer` means the
sensor did not acknowledge its address, `ID 0x39 APDS9930` is the expected
identifier (the chip answers, so check `VL`, power quality and pull-ups),
`ID 0x12 APDS9930` is an alternative identifier reported by some APDS-9930
modules, `ID: 0xNN` is an unknown identifier, and `ID 0xAB APDS9960` (or
`0x9C` / `0xA8`) means the board holds an APDS-9960 and needs the
`apds9960` example instead.
A 3.3 V-only module powered from 5 V can be damaged: use 3.3 V on VCC and VL
unless the breakout has its own regulator.

## Build

```sh
rustup target add riscv32imac-unknown-none-elf
cargo build --release --bin apds9930
rust-objcopy -O binary \
  target/riscv32imac-unknown-none-elf/release/apds9930 \
  target/riscv32imac-unknown-none-elf/release/apds9930.bin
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

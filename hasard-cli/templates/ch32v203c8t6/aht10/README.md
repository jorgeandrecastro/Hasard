# {{project-name}}

Minimal Hasard CH32V203C8T6 project for an AHT10 temperature/humidity sensor
with a 128x64 SSD1306 OLED display.

## Wiring

| Device | CH32V203C8T6 |
|---|---|
| OLED VCC / AHT10 VCC | 3.3 V |
| OLED GND / AHT10 GND | GND |
| OLED SCL / AHT10 SCL | PB6/I2C1 |
| OLED SDA / AHT10 SDA | PB7/I2C1 |

Both devices share the same I2C bus. The OLED address is `0x3C`; the AHT10
address is fixed to `0x38`. Add 4.7 kOhm pull-ups if they are not present.

## Behavior

On boot, the firmware initializes the OLED once and shows a `booting...`
screen. This proves the MCU and display are running even if the sensor is not
connected yet.

The firmware keeps the OLED and the sensor on a shared asynchronous I2C bus
(`I2cDevice`). The SSD1306 driver keeps a 1 KiB framebuffer in RAM: each update
is drawn into that framebuffer and flushed once, while the display itself is
never re-initialized. This avoids blanking and flicker between measurements.
The sensor is initialized once and re-initialized only after a failed read.

Each second, the firmware reads the AHT10, displays the temperature and
humidity, and updates a counter at the bottom of the screen:

- a moving `updates:` counter means the firmware loop is alive;
- `AHT10 absent / check wiring` means the sensor did not acknowledge on I2C
  (wiring, power, pull-ups or address); the firmware keeps retrying.

## Build

```sh
rustup target add riscv32imac-unknown-none-elf
cargo build --release --bin aht10
rust-objcopy -O binary \
  target/riscv32imac-unknown-none-elf/release/aht10 \
  target/riscv32imac-unknown-none-elf/release/aht10.bin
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

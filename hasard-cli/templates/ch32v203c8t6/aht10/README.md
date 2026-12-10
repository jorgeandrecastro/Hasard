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

If flashing stops with `Operation timed out`, the card is visible to USB but
the bootloader did not answer. Put it in BOOT/bootloader mode, press RESET,
keep BOOT asserted while RESET is released, reconnect only if needed, and
retry `./flash.sh`. Use a direct USB 2.0 port/cable and close other WCHISP or
CH32 flashing tools first.

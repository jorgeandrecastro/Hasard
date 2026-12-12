# CH32V203C8T6 SSD1306 example

This example tests the CH32V203 I2C1 master with a 128x64 SSD1306 OLED.

## Wiring

| OLED | CH32V203C8T6 |
|---|---|
| VCC | 3.3 V |
| GND | GND |
| SCL | PB6 |
| SDA | PB7 |

Add 4.7 kOhm pull-up resistors on PB6 and PB7 if the OLED module does not
include them. The default OLED address is `0x3C`.

## Build

```sh
cd hasard-ch32/examples
cargo build --release --bin ssd1306
```

Firmware:

```text
target/riscv32imac-unknown-none-elf/release/ssd1306
```

Create a raw binary for `wchisp`:

```sh
rust-objcopy -O binary \
  target/riscv32imac-unknown-none-elf/release/ssd1306 \
  target/riscv32imac-unknown-none-elf/release/ssd1306.bin
```

## Flash

Put the board in its bootloader mode, connect it, then run:

```sh
wchisp probe
wchisp flash target/riscv32imac-unknown-none-elf/release/ssd1306.bin
```

If `wchisp probe` finds no device, hold BOOT0/BOOT, press RESET, and reconnect
the board before flashing.

## Async I2C polling test

This branch builds an OLED-only async I2C test without `i2c-irq`:

```sh
cd hasard-ch32/examples
cargo build --release --bin i2c-async-polling
rust-objcopy -O binary \
  target/riscv32imac-unknown-none-elf/release/i2c-async-polling \
  target/riscv32imac-unknown-none-elf/release/i2c-async-polling.bin
wchisp flash target/riscv32imac-unknown-none-elf/release/i2c-async-polling.bin
```

The OLED should display `Async I2C`, `Polling mode` and `OLED: PASS`. This
validates the async I2C state machine through cooperative polling, with no
I2C1_EV/I2C1_ER interrupt handlers involved.

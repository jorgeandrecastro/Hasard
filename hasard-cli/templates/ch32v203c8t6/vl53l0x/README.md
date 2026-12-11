# {{project-name}}

Minimal Hasard CH32V203C8T6 project for a VL53L0X time-of-flight distance
sensor (TOF200C module) with a 128x64 SSD1306 OLED display.

## Wiring

| Device | Signal | CH32V203C8T6 | Address |
|---|---|---|---|
| OLED | VCC | 3.3 V | |
| OLED | GND | GND | |
| OLED | SCL | PB6/I2C1 | `0x3C` |
| OLED | SDA | PB7/I2C1 | |
| VL53L0X | VCC/VIN | 3.3 V | |
| VL53L0X | GND | GND | |
| VL53L0X | SCL | PB6/I2C1 | `0x29` |
| VL53L0X | SDA | PB7/I2C1 | |
| VL53L0X | XSHUT | 3.3 V | |
| VL53L0X | GPIO1/INT | unconnected | |

Both devices share the same I2C bus. The VL53L0X answers at `0x29` after
power-up. Tie `XSHUT` high (3.3 V): if the breakout exposes it and leaves it
floating, the sensor stays in reset. `XSHUT` only needs a GPIO when several
sensors share the bus and must be enabled one at a time. `GPIO1`/`INT` is
configured as "new sample ready" but is not used by this example.

Use 3.3 V on `VCC` unless the breakout has its own regulator. Add 4.7 kOhm
pull-ups on `SDA` and `SCL` if the modules do not provide them. The laser is
eye-safe (Class 1) but avoid looking directly into the emitter window.

## Behavior

On boot, the firmware initializes the OLED once and shows a `booting...` screen.
This proves the MCU and display are running even if the sensor is not
connected yet.

The firmware keeps the OLED and the VL53L0X on a shared asynchronous I2C bus
(`I2cDevice`). The SSD1306 driver keeps a 1 KiB framebuffer in RAM: each update
is drawn into that framebuffer and flushed once, while the display itself is
never re-initialized. This avoids the blanking and flicker caused by clearing
and re-initializing the panel on every cycle.

Each second, the firmware initializes the VL53L0X, takes one single-shot
measurement, reads the model identifier and updates:

- `Dist:` the measured distance in millimetres;
- `Status:` the decoded range status (`Valid`, `Signal weak`, `Too close`,
  `Phase fail`, `HW fail` or `No meas.`);
- `Out of range` when no target is within about 1.2 m (the sensor reports
  `8190` mm or more);
- `upd:` a counter proving the firmware loop is alive.

Both devices share the same bus through an asynchronous mutex, so no driver has
to release the bus for the other. The sensor is still initialized before each
measurement so it recovers automatically after a failed I2C transaction.

`VL53L0X no data` means the sensor answered but a measurement did not finish
in time; the firmware retries on the next cycle. `VL53L0X absent` means the
sensor did not answer on I2C or did not accept the initialization (wiring,
power, `XSHUT` or pull-ups); the firmware keeps retrying. The next line shows
the identifier read on the bus: `I2C: no answer` means the sensor did not
acknowledge its address, `ID 0xEE VL53L0X` is the expected identifier (the chip
answers, so check power quality and pull-ups), and `ID: 0xNN` is an unexpected
identifier.

## Build

```sh
rustup target add riscv32imac-unknown-none-elf
cargo build --release --bin vl53l0x
rust-objcopy -O binary \
  target/riscv32imac-unknown-none-elf/release/vl53l0x \
  target/riscv32imac-unknown-none-elf/release/vl53l0x.bin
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

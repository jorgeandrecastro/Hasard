# {{project-name}}

Minimal Hasard CH32V203C8T6 project for an LD2410C 24 GHz millimeter-wave
presence radar with a 128x64 SSD1306 OLED display.

## Wiring

| Device | Signal | CH32V203C8T6 | Address |
|---|---|---|---|
| OLED | VCC | 3.3 V | |
| OLED | GND | GND | |
| OLED | SCL | PB6/I2C1 | `0x3C` |
| OLED | SDA | PB7/I2C1 | |
| LD2410C | VCC | 5 V | |
| LD2410C | GND | GND | |
| LD2410C | TX | PA10/USART1 RX | |
| LD2410C | RX | PA9/USART1 TX | |
| LD2410C | OUT | not used | |

Connect the radar TX to the MCU RX (PA10) and the radar RX to the MCU TX
(PA9); the RX wire is only needed to reconfigure the radar and can be left
unconnected for this example. Both boards must share the same ground. The
LD2410C runs from 5 V but its UART is 3.3 V logic, so no level shifter is
needed. The OLED stays on I2C1 with PB6/PB7, clocked at 400 kHz.

The example uses the LD2410C default UART configuration: 256000 baud, 8N1.
USART1 runs from the reset HSI clock (8 MHz), which produces 256000 baud
within the 1 % tolerance. If you configured the radar to another baud rate,
update `UART_BAUD` at the top of `src/main.rs`.

## Behavior

On boot, the firmware initializes the OLED once and shows a `booting...`
screen. It then displays `Waiting for UART...` until the first complete frame
arrives.

The radar continuously streams target reports. The firmware reassembles frames
from a 256-byte ring buffer between the `F4 F3 F2 F1` header and the
`F8 F7 F6 F5` tail, accepting both normal (`0x02`) and engineering (`0x01`)
target frames; engineering mode only adds per-gate energies, so the same
target fields are displayed. It then shows:

- `State:` no target, moving, stationary or both;
- `Move:` moving target distance and energy, in cm and percent;
- `Still:` stationary target distance and energy;
- `upd:` a counter proving the firmware loop is alive.

If the radar answers but a measurement is missing, the previous reading stays
on screen. USART1 overruns happen when a radar frame arrives while the OLED is
being refreshed at 400 kHz: the partial frame is discarded and the next
complete frame is displayed, without showing a UART error. Framing, noise and
parity errors are shown on the last line (`UART: framing error`, etc.) with a
`check baud/pins` hint while the firmware keeps retrying; check the ground
connection and the 256000 baud setting.

The SSD1306 driver keeps a 1 KiB framebuffer in RAM, so the display is
initialized once and each update is drawn in memory and flushed in one pass,
without blanking or flickering.

## Build

```sh
rustup target add riscv32imac-unknown-none-elf
cargo build --release --bin ld2410c
rust-objcopy -O binary \
  target/riscv32imac-unknown-none-elf/release/ld2410c \
  target/riscv32imac-unknown-none-elf/release/ld2410c.bin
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

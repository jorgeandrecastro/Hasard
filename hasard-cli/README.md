# hasard-cli

`hasard-cli` generates ready-to-build starter projects for the Hasard embedded
Rust ecosystem: HAL selection, linker files, `.cargo/config.toml`, flashing
script, wiring notes and a working firmware example.

## Install

```sh
cargo install hasard-cli
```

## Quick start

```sh
hasard-cli new my-project --chip <chip> --example <example>
cd my-project
```

The generated directory contains:

- `Cargo.toml` pinned to the current `hasard-*` releases;
- `.cargo/config.toml` with the right target and linker settings;
- `src/main.rs` with a complete working example, including the default pin
  assignments (adjust them for your wiring);
- a `README.md` with the wiring table and build/flash instructions;
- `flash.sh` for boards that support scripted flashing.

To see the available chips and examples:

```sh
hasard-cli new --help
hasard-cli help new
```

`hasard-cli quirky` prints the Quirky mascot in the terminal.

## Supported combinations

| Chip | Examples | Rust target | Flashing |
|---|---|---|---|
| `ch32v203c8t6` | `ssd1306`, `aht10`, `lm75a`, `apds9960`, `apds9930`, `vl53l0x`, `ld2410c` | `riscv32imac-unknown-none-elf` | `./flash.sh` (`wchisp`) |
| `esp32-c3` | `ld2410c`, `ssd1306`, `gc9a01`, `quirky` | `riscv32imc-unknown-none-elf` | `espflash` |
| `pico2` | `quirky` | `riscv32imac-unknown-none-elf` | `./flash.sh` (`picotool`) |
| `pico2-w` | `quirky`, `quirky-pio` | `riscv32imac-unknown-none-elf` | `./flash.sh` (`picotool`) |

## CH32V203C8T6

### SSD1306 OLED

```sh
hasard-cli new my-ch32-display --chip ch32v203c8t6 --example ssd1306
cd my-ch32-display
./flash.sh
```

Displays a static frame on a 128x64 SSD1306.

| Signal | Pin |
|---|---|
| SCL | PB6/I2C1 |
| SDA | PB7/I2C1 |
| I2C address | `0x3C` |

### AHT10 + SSD1306

```sh
hasard-cli new my-ch32-sensor --chip ch32v203c8t6 --example aht10
cd my-ch32-sensor
./flash.sh
```

Reads an AHT10 temperature/humidity sensor and displays the values on a 128x64
SSD1306. Both devices share the same I2C1 bus. The OLED keeps its 1 KiB
framebuffer in RAM and is initialized once, so updates are drawn in memory and
flushed without flicker. The firmware shows a `booting...` screen first, then
updates the temperature, humidity and an `updates:` counter every second. If
the sensor does not answer, the OLED shows `AHT10 absent / check wiring` and
keeps retrying.

| Device | Signal | Pin | Address |
|---|---|---|---|
| AHT10 | SCL | PB6/I2C1 | `0x38` |
| AHT10 | SDA | PB7/I2C1 | |
| SSD1306 | SCL | PB6/I2C1 | `0x3C` |
| SSD1306 | SDA | PB7/I2C1 | |

### LM75A + SSD1306

```sh
hasard-cli new my-ch32-temp --chip ch32v203c8t6 --example lm75a
cd my-ch32-temp
./flash.sh
```

Reads an LM75A temperature sensor and displays it on a 128x64 SSD1306 over the
same I2C1 bus. The default LM75A address is `0x48` (A0/A1/A2 tied low); other
pin combinations select `0x48..=0x4F` (see `hasard_lm75a::Address`). The OLED
keeps its 1 KiB framebuffer in RAM and is initialized once, so updates are
drawn in memory and flushed without flicker. The firmware shows a `booting...`
screen first, then updates the temperature and an `updates:` counter every
second. If the sensor does not answer, the OLED shows `LM75A absent / check
wiring` and keeps retrying.

| Device | Signal | Pin | Address |
|---|---|---|---|
| LM75A | SCL | PB6/I2C1 | `0x48` |
| LM75A | SDA | PB7/I2C1 | |
| SSD1306 | SCL | PB6/I2C1 | `0x3C` |
| SSD1306 | SDA | PB7/I2C1 | |

### APDS-9960 + SSD1306

```sh
hasard-cli new my-ch32-prox --chip ch32v203c8t6 --example apds9960
cd my-ch32-prox
./flash.sh
```

Reads an APDS-9960 ambient light, RGB and proximity sensor and displays the
values on a 128x64 SSD1306 over the same I2C1 bus. The APDS-9960 address is
fixed at `0x39`; `VL` powers the infrared LED and must be tied to 3.3 V. The
OLED keeps its 1 KiB framebuffer in RAM and is initialized once, so updates are
drawn in memory and flushed without flicker. The firmware shows a `booting...`
screen first, then updates the clear light channel, normalized RGB, proximity
and an `upd:` counter every second. If the sensor does not answer, the OLED shows
`APDS9960 absent` and the ID read on the bus (`I2C: no answer`, `ID 0x39
APDS9930` for a mislabeled APDS-9930, or `ID: 0xNN`) to help diagnose wiring,
address or clone-ID problems, and keeps retrying.

| Device | Signal | Pin | Address |
|---|---|---|---|
| APDS-9960 | SCL | PB6/I2C1 | `0x39` |
| APDS-9960 | SDA | PB7/I2C1 | |
| APDS-9960 | VL | 3.3 V | |
| SSD1306 | SCL | PB6/I2C1 | `0x3C` |
| SSD1306 | SDA | PB7/I2C1 | |

### APDS-9930 + SSD1306

```sh
hasard-cli new my-ch32-light --chip ch32v203c8t6 --example apds9930
cd my-ch32-light
./flash.sh
```

Reads an APDS-9930 ambient light and proximity sensor and displays the
values on a 128x64 SSD1306 over the same I2C bus. The APDS-9930 address is
fixed at `0x39`; `VL` powers the infrared LED and must be tied to 3.3 V. The
OLED keeps its 1 KiB framebuffer in RAM and is initialized once, so updates are
drawn in memory and flushed without flicker. The firmware shows a `booting...`
screen first, then polls the sensor status until both measurements are valid
and updates the clear light channel (`Light:`), the infrared channel (`IR:`),
the proximity (`Prox:`) and an `upd:` counter every second. If the sensor answers
but no measurement becomes ready in time, the OLED shows `APDS9930 no data` and
retries on the next cycle. If the sensor does not answer, the
OLED shows `APDS9930 absent` and the ID read on the bus (`I2C: no answer`,
`ID 0x39 APDS9930` is the expected identifier, `ID 0x12 APDS9930` is an
alternative identifier reported by some APDS-9930 modules, `ID: 0xNN` is
an unknown identifier, or `ID 0xAB APDS9960` (or `0x9C` / `0xA8`) means
the board holds an APDS-9960 and needs the `apds9960` example) to help
diagnose wiring, address or clone-ID problems, and keeps retrying.

| Device | Signal | Pin | Address |
|---|---|---|---|
| APDS-9930 | SCL | PB6/I2C1 | `0x39` |
| APDS-9930 | SDA | PB7/I2C1 | |
| APDS-9930 | VL | 3.3 V | |
| SSD1306 | SCL | PB6/I2C1 | `0x3C` |
| SSD1306 | SDA | PB7/I2C1 | |

### VL53L0X + SSD1306

```sh
hasard-cli new my-ch32-tof --chip ch32v203c8t6 --example vl53l0x
cd my-ch32-tof
./flash.sh
```

Reads a VL53L0X time-of-flight distance sensor (TOF200C module) and displays
the distance and range status on a 128x64 SSD1306 over the same I2C1 bus. The
VL53L0X answers at `0x29`; the OLED uses `0x3C`. Tie `XSHUT` high (3.3 V)
when the breakout exposes it; a floating `XSHUT` keeps the sensor in reset.
The OLED driver keeps its 1 KiB framebuffer in RAM, so the display is
initialized once at boot and each update is drawn in memory and flushed in one
pass, without blanking or flickering. Both drivers stay on a shared asynchronous
I2C bus; the sensor is initialized before each measurement. The firmware shows a
`booting...` screen first, then takes one single-shot measurement per second
and updates the distance (`Dist:`), the decoded status (`Status:`), an
`Out of range` message when no target is within about 1.2 m, and an `upd:`
counter. If a measurement times out, the OLED
shows `VL53L0X no data` and retries. If the sensor does not answer, the OLED
shows `VL53L0X absent` and the ID read on the bus (`I2C: no answer`,
`ID 0xEE VL53L0X` is the expected identifier, `ID: 0xNN` is unexpected) to
help diagnose wiring, power or pull-up problems, and keeps retrying.

| Device | Signal | Pin | Address |
|---|---|---|---|
| VL53L0X | SCL | PB6/I2C1 | `0x29` |
| VL53L0X | SDA | PB7/I2C1 | |
| VL53L0X | XSHUT | 3.3 V | |
| SSD1306 | SCL | PB6/I2C1 | `0x3C` |
| SSD1306 | SDA | PB7/I2C1 | |

### LD2410C radar + SSD1306

```sh
hasard-cli new my-ch32-radar --chip ch32v203c8t6 --example ld2410c
cd my-ch32-radar
./flash.sh
```

Reads LD2410C 24 GHz presence radar frames over USART1 and displays the target
state, moving/stationary distance and energy on a 128x64 SSD1306 over I2C1.
The radar default UART is 256000 baud, 8N1, which USART1 produces from the
8 MHz HSI clock within the 1 % tolerance. The firmware reassembles frames from
a ring buffer, keeps the display on a shared asynchronous I2C bus and updates
the OLED without flicker. If the radar does not answer yet, the OLED shows
`Waiting for UART...`; an overrun caused by a frame arriving during the OLED
refresh at 400 kHz is recovered silently, while framing, noise and parity
errors are reported on the last line (`UART: ...`) with a `check baud/pins`
hint while the firmware keeps retrying.

| Device | Signal | Pin |
|---|---|---|
| LD2410C | VCC | 5 V |
| LD2410C | GND | GND |
| LD2410C | TX | PA10/USART1 RX |
| LD2410C | RX | PA9/USART1 TX |
| SSD1306 | SCL | PB6/I2C1 (`0x3C`) |
| SSD1306 | SDA | PB7/I2C1 |

### Flashing the CH32

`./flash.sh` builds the RISC-V ELF, converts it to a raw `.bin` and flashes the
board with `wchisp` in bootloader mode. If `wchisp` returns
`Operation timed out`, the USB device is detected but the bootloader is not
answering: put the board in BOOT/bootloader mode, press RESET, keep BOOT
asserted while RESET is released, reconnect if needed and retry. Use a direct
USB 2.0 port/cable and close other WCH/CH32 flashing tools.

## ESP32-C3

All ESP32-C3 projects target `riscv32imc-unknown-none-elf` and are flashed with
`espflash`:

```sh
cargo install espflash
rustup target add riscv32imc-unknown-none-elf
cargo build --release --target riscv32imc-unknown-none-elf --bin <bin>
espflash flash --monitor target/riscv32imc-unknown-none-elf/release/<bin>
```

### LD2410C radar (UART + SSD1306)

```sh
hasard-cli new my-radar --chip esp32-c3 --example ld2410c
cd my-radar
```

Uses UART1 on GPIO 6/21 for the LD2410C and I2C (SCL GPIO 5, SDA GPIO 4) for
the SSD1306 (`0x3C`). Adjust the pin constants at the top of `src/main.rs` for
your wiring.

### SSD1306 OLED

```sh
hasard-cli new my-display --chip esp32-c3 --example ssd1306
cd my-display
```

Displays `Hello Hasard` while the GPIO 8 LED blinks. Connect the OLED over I2C
with SCL on GPIO 5 and SDA on GPIO 4 (address `0x3C`).

### GC9A01 round SPI display

```sh
hasard-cli new my-gc9a01 --chip esp32-c3 --example gc9a01
cd my-gc9a01
```

Default pins: `SCL` GPIO2, `SDA` GPIO3, `CS` GPIO8, `DC` GPIO9, `RST` GPIO10.
`MISO`, `BL` and `BLK` are not required if the module does not expose them.
SPI mode 0, MSB first. Adjust pins in `src/gc9a01.rs`.

### Quirky sprite

```sh
hasard-cli new my-quirky --chip esp32-c3 --example quirky
cd my-quirky
```

Displays the Quirky mascot on an SSD1306 over I2C (SCL GPIO 5, SDA GPIO 4,
`0x3C`) while the GPIO 8 LED blinks.

## Pico 2

```sh
hasard-cli new my-pico2 --chip pico2 --example quirky
cd my-pico2
./flash.sh
```

Displays Quirky on a 128x64 SSD1306 and blinks the onboard GP25 LED.

| SSD1306 | Pico 2 |
|---|---|
| VCC | 3.3V (pin 36) |
| GND | GND (pin 38) |
| SDA | GP4 (pin 6) |
| SCL | GP5 (pin 7) |
| I2C address | `0x3C` |

Use a 3.3V-compatible display. Flashing requires Bash, `picotool` and `sudo`;
connect the board in BOOTSEL mode.

## Pico 2 W

### ST7789V, hardware SPI

```sh
hasard-cli new my-quirky --chip pico2-w --example quirky
cd my-quirky
./flash.sh
```

### ST7789V, PIO

```sh
hasard-cli new my-quirky-pio --chip pico2-w --example quirky-pio
cd my-quirky-pio
./flash.sh
```

Both variants display Quirky on an ST7789V and blink the onboard LED. The PIO
variant is experimental and does not use the hardware SPI peripheral. Flashing
requires Bash, `picotool` and `sudo`; connect the board in BOOTSEL mode. See the
generated README for wiring and panel configuration.

## Version 0.23.0

The CH32 `ld2410c` template now keeps a `check baud/pins` hint visible with
USART1 receive errors, including when a previous radar reading is still
displayed.

- **0.23.0** fixed the `ld2410c` UART error screen, documented the hint,
  recovered silently from OLED-refresh overruns and raised I2C1 to 400 kHz.
- **0.22.0** updated the CH32 templates to `hasard-ch32` 0.6.0 and the
  `ld2410c` template to the robust UART API.
- **0.21.0** added the CH32V203C8T6 `ld2410c` template (LD2410C radar over
  USART1 + SSD1306 over I2C1).

## Version 0.22.0

All CH32V203C8T6 templates now depend on `hasard-ch32` 0.6.0, which hardens
USART1: optional parity and stop bits, baud-rate validation within 1 %,
receive error reporting (overrun, framing, noise, parity), cancel-safe async
reads/writes, and a single-instance guard. The `ld2410c` template surfaces
those UART errors on the OLED.

## Version 0.19.0

All CH32V203C8T6 templates now depend on `hasard-ch32` 0.5.0. The CH32 release
records hardware validation for blocking I2C and cooperative async polling,
including 1-, 2-, 3- and 4-byte reads, address NACK handling and transaction
cancellation. Interrupt-driven I2C waits remain experimental.

- **0.20.0** aligned CH32 project generation with `hasard-ch32` 0.5.0 and
  documented the validated polling/blocking I2C behavior.

## Version 0.17.0

All templates use the current Hasard patch releases: `hasard-rp` 0.9.1,
`hasard-cyw43` 0.7.2, `hasard-cyw43-pio` 0.9.1, `hasard-esp32-c3-hal` 0.4.0,
`hasard-executor` 0.4.2 and `hasard-time` 0.5.2. The CH32 sensor projects also
use `hasard-aht10` 0.1.1, `hasard-lm75a` 0.1.0, `hasard-apds9960` 0.1.0,
`hasard-apds9930` 0.1.0 and `hasard-vl53l0x` 0.1.0. They also use
`hasard-embedded-hal` 0.5.2 and `hasard-sync` 0.3.2 for their shared I2C
buses.
These versions are available on crates.io.

- **0.10.0** added the CH32V203C8T6 `aht10` template (AHT10 + SSD1306).
- **0.10.1** clarified this README and completed the changelog.
- **0.11.0** fixed the generated CH32 AHT10 `flash.sh` (truncated timeout
  message / premature end-of-file) and added a `bash -n` regression test.
- **0.11.1** made the CH32 AHT10 example display a boot screen before touching
  the sensor and report sensor errors on the OLED instead of hanging.
- **0.12.0** added the CH32V203C8T6 `lm75a` template (LM75A + SSD1306).
- **0.13.0** added the CH32V203C8T6 `apds9960` template (APDS-9960 + SSD1306).
- **0.14.0** added the CH32V203C8T6 `apds9930` template (APDS-9930 + SSD1306).
- **0.14.1** fixed the CH32V203C8T6 `apds9930` template: it now polls the
  sensor status until the light and proximity measurements are valid and
  reports `APDS9930 no data` instead of `APDS9930 absent` on a transient
  not-ready state.
- **0.16.0** added the CH32V203C8T6 `vl53l0x` template (VL53L0X + SSD1306),
  using `hasard-vl53l0x` 0.1.0. The OLED framebuffer is kept in RAM and the
  display is initialized once, so updates no longer blank or flicker.
- **0.17.0** applied the shared I2C bus and persistent SSD1306 framebuffer to
  the remaining CH32 sensor templates (`aht10`, `lm75a`, `apds9960`,
  `apds9930`), so every CH32 sensor example initializes the display once and
  refreshes without blanking or flicker.

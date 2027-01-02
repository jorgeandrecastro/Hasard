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

- `Cargo.toml` with minimum compatible `hasard-*` versions;
- `.cargo/config.toml` with the right target and linker settings;
- `src/main.rs` with a complete working example, including the default pin
  assignments (adjust them for your wiring);
- a `README.md` with the wiring table and build/flash instructions;
- `flash.sh` for boards that support scripted flashing.

The templates require `hasard-bl61x-hal` up to 0.26.0, `hasard-esp32-c3-hal`
0.26.0, `hasard-ch32` 0.21.0, `hasard-rp` 0.15.4 (and `hasard-cyw43-pio` 0.11.0
for `pico2-w`) or `hasard-bk7238-hal` 0.5.0 (with `hasard-bk7238-pac` 0.1.0),
depending on the chip. BK7238 async multitask uses `hasard-executor-noatomic`
(validated on XH-WB3S for timer wakes + OLED/UART/PWM).
- CH32V203C8T6: `crc-test` (hardware CRC, PA15 blink PASS).
- CH32V203C8T6: `i2c-irq-ssd1306` (async I2C driven by PFIC interrupts, shows IRQ count on OLED)

These versions must be published before the generated projects can resolve them
from crates.io. `hasard-esp32-c3-hal` 0.26.0 is a breaking HAL/PAC alignment
release; every generated `esp32-c3` template requires it so SYSTIMER, ADC1-IRQ
and I2C-IRQ examples compile.

To see the available chips and examples:

```sh
hasard-cli new --help
hasard-cli help new
```

`hasard-cli quirky` prints the Quirky mascot in the terminal.

## Supported combinations

| Chip | Examples | Rust target | Flashing |
|---|---|---|---|
| `ch32v203c8t6` | `ssd1306`, `i2c-irq-ssd1306`, `aht10`, `lm75a`, `apds9960`, `apds9930`, `vl53l0x`, `ld2410c`, `uart-irq-ld2410c`, `uart-dma-*`, `iwdg-reset`, `crc-test`, `tim2-capture`, `gpio-irq-button`, `adc1-*`, `spi1-*`, `pwm-led-fade`, `dma-mem2mem`, `gc9a01-quirky` | `riscv32imac-unknown-none-elf` | `./flash.sh` (`wchisp`) |
| `esp32-c3` | `ld2410c`, `ssd1306`, `gc9a01`, `quirky`, `adc1`, `pwm-led-fade`, `gpio-irq-button`, `temp-sensor`, `rng`, `timer`, `sha256`, `rtos-hasard-smoke` | `riscv32imc-unknown-none-elf` | `espflash` |
| `bl616` | `quirky`, `ld2410c`, `gc9a01`, `boot-button`, `servo`, `flame-ssd1306`, `wdg-dma-ssd1306`, `trng`, `sha256`, `aes128`, `ssd1306-counter`, `rtos-ssd1306-counter`, `rtos-hasard-smoke`, `wifi-sdk-rust` | `riscv32imafc-unknown-none-elf` | `./flash.sh` / `./build.sh` (Bouffalo Lab SDK) |
| `pico2` | `quirky`, `sha256`, `trng`, `rng`, `hmac-sha256`, `crypto`, `otp-crypto`, `rtos-hasard-smoke` | `riscv32imac-unknown-none-elf` | `./flash.sh` (`picotool`) |
| `pico2-w` | `quirky`, `quirky-pio` | `riscv32imac-unknown-none-elf` | `./flash.sh` (`picotool`) |
| `bk7238` | `quirky`, `irq-tick`, `async-tick`, `pwm-oled`, `async-noatomic` | `thumbv5te-none-eabi` (nightly + `build-std=core`) | `./flash.sh` (`ltchiptool`) |
| `gd32vw553` | `quirky`, `quirky-async`, `st7789v`, `iwdg-reset`, `pwm-led-fade`, `adc-temp`, `gpio-irq-button`, `rtos-hasard-smoke` | `riscv32imafc-unknown-none-elf` | `./flash.sh` (`GD_DRIVE=` copy, `OPENOCD_CFG=`, or `TYUTOOL=1` ISP) |

### BL616 quick test (hardware-validated: `ssd1306-counter`)

```sh
# generate (run CLI from host target; do not build the CLI for riscv)
env -u CARGO_BUILD_TARGET cargo install hasard-cli
hasard-cli new bl616-counter --chip bl616 --example ssd1306-counter
cd bl616-counter

# build
BL_SDK_BASE=/path/to/bouffalo_sdk cargo build --release --target riscv32imafc-unknown-none-elf

# flash (hold BOOT at prompt; set PORT if not /dev/ttyACM0)
PORT=/dev/ttyUSB0 BL_SDK_BASE=/path/to/bouffalo_sdk ./flash.sh
```

Wiring (SSD1306): `SCL=GPIO14`, `SDA=GPIO11`, `VCC=3V3`, `GND=GND`, addr `0x3C`.

FreeRTOS variant (same wiring/flash command): `--example rtos-ssd1306-counter` uses `hasard-bl61x-rtos-ffi` (FreeRTOS task) instead of `hasard-executor`/`hasard-ssd1306`.

WiFi v1 (HW-validated): `--example wifi-sdk-rust` builds a Rust staticlib linked into a Bouffalo SDK FreeRTOS/lwIP `wifi_sta` app (SDK owns WiFi/blobs; Rust runs as a FreeRTOS task). **1 board + 1 SSD1306** (SCL=GPIO14 SDA=GPIO11, like quirky), WiFi/IP status shown on screen (no UART). Requires `BL_SDK_BASE`, RISC-V GCC toolchain, and `WIFI_SSID`/`WIFI_PASS` (or `ssid`/`pass`).

```bash
hasard-cli new bl616-wifi --chip bl616 --example wifi-sdk-rust
cd bl616-wifi
export BL_SDK_BASE=/path/to/bouffalo_sdk
export WIFI_SSID="..." WIFI_PASS="..."
./build.sh
# BOOT held at reset, then normal reset:
COMX=/dev/ttyUSB0 ./build.sh flash
```

### Troubleshooting

- `anstyle` / `cannot find trait Copy ...` while running `hasard-cli`: the CLI was built for a no_std target. Run with host target and clear env: `env -u CARGO_BUILD_TARGET cargo run --target x86_64-unknown-linux-gnu -- ...` (or `cargo install hasard-cli`).
- `project name must start with an ASCII letter...`: pass a name, not a path (`new bl616-counter`, not `/tmp/bl616-counter`).
- `failed to select a version for hasard-bl61x-hal = ^0.14.1`: generated project needs published HAL versions; update/install latest `hasard-cli` (`cargo install hasard-cli`) or patch locally for dev.
- Flash `could not open port /dev/ttyACM0`: wrong port. Check `ls /dev/ttyUSB* /dev/ttyACM*` and pass `PORT=/dev/ttyUSB0 ... ./flash.sh`; keep BOOT pressed at prompt.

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

### GPIO IRQ button + SSD1306

```sh
hasard-cli new my-ch32-btn --chip ch32v203c8t6 --example gpio-irq-button
cd my-ch32-btn && ./flash.sh
```

Button on PA0 (pull-up to GND), EXTI IRQ wakes async task; OLED shows press/IRQ count.

### ADC1 potentiometer (async IRQ)

```sh
hasard-cli new my-ch32-adc --chip ch32v203c8t6 --example adc1-pot
cd my-ch32-adc
./flash.sh
```

Reads PA1 (ADC1_CH1) with async EOC IRQ and shows `raw/mv/irqs` on SSD1306.
Potentiometer middle -> PA1, sides -> GND / 3.3V.

### SPI1 loopback

```sh
hasard-cli new my-ch32-spi --chip ch32v203c8t6 --example spi1-loopback
cd my-ch32-spi
./flash.sh
```

SPI1 master async IRQ (PA5=SCK, PA6=MISO, PA7=MOSI, mode 0). Put a jumper **PA7<->PA6**:
OLED shows `tx==rx`, `ok` increments, `bad=0`, `irqs` increments (hardware-validated on CH32V203C8T6).

### GC9A01 Quirky (SPI1 async)

```sh
hasard-cli new my-ch32-lcd --chip ch32v203c8t6 --example gc9a01-quirky
cd my-ch32-lcd
./flash.sh
```

GC9A01 240x240 over SPI1 (async IRQ): shows Quirky sprite + counter, blinks LED (PA15).
Wiring: PA5=SCK, PA7=MOSI, PA4=CS, PA3=DC, PA2=RST, BLK=3V3.

### SSD1306 + I2C IRQ (async)

```sh
hasard-cli new my-ch32-irq --chip ch32v203c8t6 --example i2c-irq-ssd1306
cd my-ch32-irq
./flash.sh
```

Async I2C on I2C1 driven by real PFIC interrupts (`i2c-irq`). The firmware runs
async SSD1306 transactions, counts I2C IRQ handler entries, and displays
`I2C: OK`, `IRQs: <n>`, `IRQ: PASS >0` on the OLED (hardware-validated on
CH32V203C8T6).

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

IRQ variant (async USART1 driven by PFIC interrupts, shows `irq:` count on OLED):

```sh
hasard-cli new my-ch32-radar-irq --chip ch32v203c8t6 --example uart-irq-ld2410c
cd my-ch32-radar-irq
./flash.sh
```

Reads LD2410C 24 GHz presence radar frames over USART1 and displays the target
state, moving/stationary distance and energy on a 128x64 SSD1306 over I2C1.
The radar default UART is 256000 baud, 8N1, which USART1 produces from the
8 MHz HSI clock within the 1 % tolerance. USART1 reads collect each burst
until the line goes idle (`hasard-ch32` 0.21.0), so frames are not cut by
overruns. The firmware reassembles normal and engineering-mode frames from a
ring buffer, keeps the display on a shared
asynchronous I2C bus and updates
the OLED without flicker. If the radar does not answer yet, the OLED shows
`Waiting for UART...`. Receive errors are counted by type (framing, noise,
parity, overrun) instead of being drawn immediately; the counters appear with
the next complete frame, with a `check baud/pins` hint for framing, noise or
parity errors.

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

## Bouffalo Lab BL616

### Quirky sprite

```sh
hasard-cli new my-bl616-quirky --chip bl616 --example quirky
cd my-bl616-quirky
BL_SDK_BASE=/path/to/bouffalo_sdk ./flash.sh
```

Displays the Quirky mascot, a `Hello Hasard!!` message and the inverted
sprite in rotation (200 ms per screen, running counter on every screen,
refreshed through the interrupt-driven I2C path) on a 128x64 SSD1306 over
I2C0 (SCL GPIO14, SDA GPIO11, `0x3C`). Add external 2.2 kOhm - 4.7 kOhm pull-ups if the OLED module
does not provide them. `bl61x` is accepted as an alias for `--chip bl616`.

Flashing requires the
[Bouffalo Lab SDK](https://github.com/bouffalolab/bouffalo_sdk): the generated
`flash.sh` uses its boot2 image, `bflb_fw_post_proc`, partition tools and
`BLFlashCommand` to add the Bouffalo bootheader and flash the board over UART.
Set `BL_SDK_BASE` to the SDK checkout; the defaults are `BOARD=bl616dk`,
`PORT=/dev/ttyACM0`, `BAUDRATE=2000000` and the 4 MB partition table. Override
`BOARD`, `PARTITION_TABLE`, `DTS` or `BOOT2` for another board or flash size,
and hold BOOT while pressing RESET to enter download mode.

The ELF is linked at `0xA0000000`; boot2 maps the firmware partition back to
that address. The example assumes a 40 MHz XTAL, configures TIMER0 from
XTAL/40 for a 1 MHz polling Hasard time driver, and runs the OLED future with
a small blocking executor (polling waits). The HAL also offers opt-in
`i2c-irq` (CLIC line 48) and `time-driver` features for interrupt-driven
executors as a foundation for later work (background computation, WiFi, …);
they are not enabled by default in this template yet. Adjust `XTAL_HZ` in
`src/main.rs` if your board uses a different crystal. The template was
validated on a BL616DK board: after flashing, the Quirky sprite rotation is
displayed on the SSD1306. Projects generated with CLI 0.30.0 must update
`hasard-bl61x-hal` to 0.7.0 (which requires PAC 0.4.0) or be regenerated to
get the generalized interrupt API and HAL time driver.

### GC9A01 round LCD (SPI, Quirky)

```sh
hasard-cli new my-bl616-gc9a01 --chip bl616 --example gc9a01
cd my-bl616-gc9a01
BL_SDK_BASE=/path/to/bouffalo_sdk ./flash.sh
```

Draws Quirky on a GC9A01 240x240 round LCD over bit-banged SPI (works on any
exposed GPIO pads), then runs a color bring-up test and refreshes
`Hello Hasard!!` plus a running counter every 200 ms on the E907 executor.

| GC9A01 | BL616 (default) |
|---|---|
| SCLK | GPIO10 |
| MOSI/SDA | GPIO16 |
| CS | GPIO12 |
| DC | GPIO13 |
| RST | GPIO15 |
| BLK | 3V3 |

### BOOT button IRQ

```sh
hasard-cli new my-bl616-boot --chip bl616 --example boot-button
cd my-bl616-boot
BL_SDK_BASE=/path/to/bouffalo_sdk ./flash.sh
```

Reads the BL616DK BOOT button (GPIO2, active-high, pull-down) via CLIC GPIO IRQ
and shows press/release state + counter on a GC9A01 (SoftSpi wiring as above).

### Servo (PWM)

```sh
hasard-cli new my-bl616-servo --chip bl616 --example servo
cd my-bl616-servo
BL_SDK_BASE=/path/to/bouffalo_sdk ./flash.sh
```

Drives a hobby servo on GPIO12 (PWM v2 MC0, 50 Hz frame, 1.0–2.0 ms pulse).
Power the servo from a suitable 5V supply with common GND to the BL616DK;
adjust `pin` in `src/main.rs`.

### Flame sensor + SSD1306 (ADC)

```sh
hasard-cli new my-bl616-flame --chip bl616 --example flame-ssd1306
cd my-bl616-flame
BL_SDK_BASE=/path/to/bouffalo_sdk ./flash.sh
```

Reads an analog flame sensor (`AO`) with the BL616 GPADC and displays `raw`,
ambient baseline and a flame level (`0..1000`) on a 128x64 SSD1306. Calibrates
ambient at boot: start with **no flame** in front of the sensor.

| Flame sensor | BL616 pin | Notes |
|---|---|---|
| `AO` | `GPIO12` | ADC CH6 (`ADC_0_CH6`). |
| `VCC` | `3V3` | 3.3V module power. |
| `GND` | `GND` | Common ground. |

| SSD1306 | BL616 pin | Notes |
|---|---|---|
| `SCL` | `GPIO14` | I2C0 SCL. |
| `SDA` | `GPIO11` | I2C0 SDA. |
| `VCC` | `3V3` | 3.3V. |
| `GND` | `GND` | Common ground. |
| DC | GPIO13 |
| RST | GPIO15 |
| BLK | 3V3 (or a GPIO output) |
| VCC/GND | 3V3 / GND |

Adjust the pin constants in `src/main.rs` for your board.

| SSD1306 | BL616 pin | Notes |
|---|---|---|
| `SCL` | `GPIO14` | I2C0 SCL. |
| `SDA` | `GPIO11` | I2C0 SDA. |
| `VCC` | `3V3` | 3.3V. |
| `GND` | `GND` | Common ground. |

### Watchdog + DMA + SSD1306

```sh
hasard-cli new my-bl616-wdg --chip bl616 --example wdg-dma-ssd1306
cd my-bl616-wdg
BL_SDK_BASE=/path/to/bouffalo_sdk ./flash.sh
```

Runs a DMA0 mem-to-mem copy and shows the copied message on SSD1306 while feeding
the watchdog (~3s reset). To verify the watchdog resets the board, comment out
`wdg.feed();` in `src/main.rs`.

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

### ADC1 potentiometer

```sh
hasard-cli new my-adc --chip esp32-c3 --example adc1
cd my-adc
```

Reads ADC1 on GPIO0 (potentiometer wiper) and prints the raw 12-bit value and
a nominal millivolt estimate. The on-board LED on GPIO8 blinks on each reading.

## BK7238 (NiceMCU XH-WB3S)

```sh
hasard-cli new my-bk7238 --chip bk7238 --example quirky
cd my-bk7238
./flash.sh build        # build + package only -> image_bk7238_app.0x011000.rbl
PORT=/dev/ttyUSB0 ./flash.sh
```

Displays Quirky on a 128x64 SSD1306 (three screens with a counter, 1 s
refresh via TIMER0), blinks the onboard LED on P6, prints `frame <n>` on
UART2 (P0 TX / P1 RX, 115200 8N1) and feeds the watchdog left running by
the bootloader. Hardware-validated on XH-WB3S.

| SSD1306 | BK7238 (XH-WB3S) |
|---|---|
| VCC | 3.3V |
| GND | GND |
| SCL | P24 (I2C2) |
| SDA | P26 (I2C2) |
| I2C address | `0x3C` |

### IRQ tick

```sh
hasard-cli new my-bk7238-irq --chip bk7238 --example irq-tick
cd my-bk7238-irq
./flash.sh build        # build + package only -> image_bk7238_app.0x011000.rbl
PORT=/dev/ttyUSB0 ./flash.sh
```

Uses TIMER1 as a 1 Hz interrupt (`IRQ_TIMER = 8`); the handler clears the
W1C timer flag and increments a tick counter. The SSD1306 shows `hb`
(500 ms loop heartbeat) and `tk` (1 Hz IRQ ticks, two `hb` beats per `tk`),
toggles LED P6 on each beat, logs `hb`/`tk` on UART2 and feeds the watchdog.
Hardware-validated on XH-WB3S. Same OLED wiring as `quirky` (SCL P24 / SDA
P26, address `0x3C`). The reset handler installs the IRQ entry in the
bootloader's low-SRAM handler table at `0x0040_0000`, matching the SDK
`intc_init` convention.

Requirements: nightly Rust (`-Z build-std=core`, Tier-3
`thumbv5te-none-eabi` target), `ltchiptool` (or `pipx`), and
`arm-none-eabi-gcc-nm` + `arm-none-eabi-objcopy` in `PATH` (symlinks
from rustup's `llvm-nm`/`llvm-objcopy` work). `flash.sh` forces
`CARGO_PROFILE_RELEASE_STRIP=none`, packages with
`ltchiptool elf2bin xh-wb3s`, copies the generated `.rbl` from the
target directory to the project root, and writes it at `0x11000` using
the UART1 download port (P11/P10). UART2 logs are on a separate port.

**Back up the bootloader before the first flash** (`0x0..0x11000`):

```sh
ltchiptool flash read -d /dev/ttyUSB0 -f bk7238 backup-full.bin
```

Put the board in BK7238 UART download mode (hold CEN to GND while
starting it, per the XH-WB3S guide), flash, then reset/release CEN.
Common pitfalls: stripping the ELF (`no symbols` /
`KeyError: '_vector_start'` in ltchiptool), missing ARM tool names,
flashing a stale root `.rbl` (ltchiptool emits it next to the ELF under
`target/...`), and expecting logs on the flashing UART (logs are UART2).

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

Pico 2 crypto examples (all use the same SSD1306 wiring, GP25 LED and
`hasard-rp` 0.13.3):

- `--example sha256`: NIST SHA-256 vectors on the RP2350 HW accelerator.
- `--example trng`: RP2350 TRNG output on screen.
- `--example rng`: global `hasard-crypto` RNG backed by the RP2350 TRNG.
- `--example hmac-sha256`: HMAC-SHA256 hardware-accelerated demo (`crypto-hmac-sha256`).
- `--example crypto`: SHA-256 HW + TRNG HW + AES-128-GCM SW + HMAC-SHA-256 HW.
- `--example otp-crypto`: provisions a random AES-128 key into OTP page 3 on
  first boot, locks page 3 (secure read-only, non-secure/bootloader
  inaccessible), then performs a SHA-256 KDF and AES-128-GCM encrypt/decrypt
  roundtrip. The key is never displayed; the OLED shows the provisioning state,
  lock status, key fingerprint and decrypt result. Hardware-validated on a
  Pico 2 (RP2350): first boot provisions and locks page 3 (`KEY PROVISIONED`,
  `PAGE3 LOCK OK`), and a reset without BOOTSEL reloads the key (`KEY LOADED`,
  same fingerprint, `dec OK msg OK`, `SECRET OK!`). **Warning: this flow
  irreversibly consumes OTP page 3; use a dedicated board.**

Pitfalls when editing the crypto templates (these caused a silent board freeze
after `UID OK`):

- Size `kdf_in` exactly: 16-byte OTP key + 13-byte context `b"hasard-otp-v2"`
  = **29 bytes**. A length mismatch in `copy_from_slice` panics; `panic-halt`
  stops the CPU, the LED stops blinking and the OLED stays on the last frame.
- AES-128-GCM AAD must be a multiple of 16 bytes (use `&[]` for none); do not
  `unwrap()` the `encrypt` result.
- Do not reset the SHA-256 accelerator from application code: it is out of
  reset at boot and touching `RESETS` while I2C/timer peripherals are active
  can wedge them (`hasard-rp` 0.13.1+ avoids this in the driver).
- OTP page 3 is permanently locked once provisioned; reflashing keeps the same
  key. If page 3 already holds other data, the template refuses to write it and
  shows `OTP KEY ERR`.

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

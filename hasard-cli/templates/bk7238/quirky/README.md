# {{project-name}}

Displays Quirky, the Hasard mascot, on a 128x64 SSD1306 OLED with a Beken
BK7238 (NiceMCU XH-WB3S board), cycling through three screens every 1 s —
Quirky, a `Hello Hasard!!` message, inverted Quirky — with a running counter
in the top-left corner on every screen. It also blinks the onboard LED on P6,
prints one `frame <n>` line per refresh on UART2, and feeds the watchdog on
each frame (the stock bootloader leaves the watchdog enabled).

## Wiring

| OLED | BK7238 (XH-WB3S) |
|---|---|
| VCC | 3.3 V |
| GND | GND |
| SCL | P24 / I2C2 |
| SDA | P26 / I2C2 |

The OLED address is `0x3C`. Add external 2.2 kOhm - 4.7 kOhm pull-ups on SCL
and SDA if the module does not provide them; the HAL enables the internal
pull-ups.

Serial logs use UART2: TX on P0, RX on P1, 115200 8N1. Flashing uses UART1
(P11 TX / P10 RX) through the board's USB-UART adapter.

## Build

The BK7238 core is a Tier-3 ARM Thumb target (`thumbv5te-none-eabi`), so
nightly Rust and `build-std=core` are required:

```sh
cargo +nightly build -Z build-std=core --release --bin quirky
```

The ELF must keep its symbols for `ltchiptool elf2bin`; the template's
release profile uses `strip = false`. If you override the profile with
`CARGO_PROFILE_RELEASE_STRIP`, set it to `none` (not `true`).

## Flash

Flashing and packaging use [ltchiptool](https://github.com/kuba2k2/ltchiptool)
plus an ARM GNU toolchain (or symlinks from `arm-none-eabi-gcc-nm` and
`arm-none-eabi-objcopy` to rustup's `llvm-nm` and `llvm-objcopy`):

```sh
./flash.sh           # build, package, flash on PORT (default /dev/ttyUSB0)
./flash.sh build     # build and package only
PORT=/dev/ttyUSB0 ./flash.sh
```

`flash.sh` produces `image_bk7238_app.0x011000.rbl` and writes it at flash
offset `0x11000`. Put the board in BK7238 UART download mode (hold CEN to GND
while starting it, per the XH-WB3S board guide), then reset it after flashing.

**Back up the bootloader first.** The factory bootloader lives at
`0x0..0x11000`; keep a full dump before flashing for recovery:

```sh
ltchiptool flash read -d /dev/ttyUSB0 -f bk7238 backup-full.bin
# or, with pipx: pipx run ltchiptool flash read -d /dev/ttyUSB0 -f bk7238 backup-full.bin
```

To flash manually after packaging:

```sh
ltchiptool flash write -d /dev/ttyUSB0 -f bk7238 -s 0x11000 image_bk7238_app.0x011000.rbl
```

## Serial logs

UART2 is separate from the UART1 flashing port:

```sh
screen /dev/ttyUSB0 115200   # P0 TX / P1 RX, Ctrl-A then K to exit
```

You should see `Hasard BK7238 boot`, the OLED banner and one `frame <n>` line
per refresh.

## Board bring-up notes

- I2C2 uses P24 as SCL (function value 3, SDK `PERIAL_MODE_4`) and P26 as SDA
  (function value 2, SDK `PERIAL_MODE_3`), with `I2C_IO_SEL` set in
  `EXTRAL_INT_CFG`.
- The HAL reads the live TIMER0 count through `TIMER0_2_READ_CTL` and
  `TIMER0_2_READ_VALUE` (`TIMER_BASE + 0x14`); `timer0_cnt` is only the period
  register. TIMER0 runs up-counting at 26 MHz, and the driver extends it to a
  monotonic 64-bit microsecond clock across the ~165 s wrap.
- The watchdog reload is a two-key sequence (`0x5A` then `0xA5`, 200 us apart)
  and needs the TIMER0 driver initialized first. Without feeding it the board
  resets after roughly 16 s (the counter restarts at 0).
- `ltchiptool elf2bin` writes the generated `.rbl` next to the ELF under
  `target/...`; `flash.sh` copies it to the project root. A stale root image
  means the build or copy step did not run after your last source change.
- The HAL is polling-only (no IRQ-driven I2C/UART/GPIO); the SSD1306 async
  API is driven by a noop-waker `block_on`.

Thanks for using the Hasard CLI!

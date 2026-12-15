# {{project-name}}

Displays Quirky, the Hasard mascot, on a 128x64 SSD1306 OLED with a Bouffalo
Lab BL616, cycling through three screens every 200 ms — Quirky, a
`Hello Hasard!!` message, inverted Quirky — with a running counter in the
top-left corner on every screen. The counter is the display-path
proof-of-life test: every refresh is a full I2C0 flush, so if the counter
freezes (or the screen stays black) the display/I2C path is broken.

## Wiring

| OLED | BL616 |
|---|---|
| VCC | 3.3 V |
| GND | GND |
| SCL | GPIO14/I2C0 |
| SDA | GPIO11/I2C0 |

The OLED address is `0x3C`. Add external 2.2 kOhm - 4.7 kOhm pull-ups on SCL
and SDA if the module does not already provide them.

## Build

```sh
rustup target add riscv32imafc-unknown-none-elf
cargo build --release --bin quirky
```

## Flash

Flashing requires the
[Bouffalo Lab SDK](https://github.com/bouffalolab/bouffalo_sdk). The SDK
provides the boot2 image, the bootheader tool (`bflb_fw_post_proc`), the
partition tools and `BLFlashCommand`; this project does not vendor them.

Clone the SDK, then point `BL_SDK_BASE` at it:

```sh
BL_SDK_BASE=/path/to/bouffalo_sdk ./flash.sh
```

Replace `/path/to/bouffalo_sdk` with the actual path of your SDK clone.

`flash.sh` builds the release ELF, adds the Bouffalo bootheader, and flashes
the boot2, partition table and firmware over UART. The defaults are
`BOARD=bl616dk`, `PORT=/dev/ttyACM0`, `BAUDRATE=2000000` and the 4 MB
`partition_cfg_4M.toml`. Hold BOOT while pressing RESET to enter UART download
mode. For another board or flash size, override `BOARD`, `PARTITION_TABLE`,
`DTS` or `BOOT2`.

The script needs `riscv64-unknown-elf-objcopy` (from the SDK toolchain) or
`rust-objcopy`/`llvm-objcopy`, plus Python 3 with the `toml` module. The SDK
normally bundles `toml`; if the flash config step fails, run
`python3 -m pip install --user toml` and retry.

## Board bring-up

The ELF is linked at the `0xA0000000` XIP flash address. `flash.sh` wraps it in
a Bouffalo image header and places it in the firmware partition, which the
BL616 boot2 maps back to `0xA0000000` before jumping to it.

The example assumes:

- XCLK/XTAL = 40 MHz. Change `XTAL_HZ` in `src/main.rs` if your board uses a
  different crystal.
- I2C0 on GPIO14 (SCL) and GPIO11 (SDA), as on the BL616DK.
- Polling by default: async I2C/timeout waits poll the status registers
  under a small blocking executor. The HAL also offers opt-in `i2c-irq`
  (CLIC line 48) and `time-driver` (TIMER0 + machine-timer `schedule_wake`)
  features for interrupt-driven executors; they are not enabled here yet.

`src/main.rs` configures TIMER0 from XTAL/40 for a 1 MHz Hasard tick, enables
the timer clock in GLB, and extends the 32-bit counter to 64 bits in software.
`hasard-ssd1306` uses that tick for its 200 ms power-on delay.

Thanks for using the Hasard CLI!

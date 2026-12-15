# {{project-name}}

Displays Quirky, the Hasard mascot, on a 128x64 SSD1306 OLED with a Bouffalo
Lab BL616, cycling through three screens every 200 ms — Quirky, a
`Hello Hasard!!` message, inverted Quirky — with a running counter in the
top-left corner on every screen. The counter is the interrupt-path
proof-of-life test: every refresh is a full I2C0 flush through the
`i2c-irq` CLIC path, so if the counter freezes (or the screen stays black)
interrupt-driven I2C is broken.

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
- The `i2c-irq` HAL feature is enabled: `I2c0::new` initializes the BL616
  CLIC and registers the I2C0 handler, and async I2C waits park on the
  interrupt. The time driver's `now()` polls the TIMER0 counter, but
  `schedule_wake` arms a TIMER0 compare (CLIC `TIMER0_CH0`) through the
  generalized `interrupt::bind` API, so a sleeping executor can park until
  expiration; this template still runs the OLED future with a small blocking
  executor. To fall back to pure polling, remove `i2c-irq` from the
  `hasard-bl61x-hal` features in `Cargo.toml` and empty `schedule_wake` in
  `src/main.rs`.

`src/main.rs` configures TIMER0 from XTAL/40 for a 1 MHz Hasard tick, enables
the timer clock in GLB, and extends the 32-bit counter to 64 bits in software.
`hasard-ssd1306` uses that tick for its 200 ms power-on delay.

Thanks for using the Hasard CLI!

# {{project-name}}

Displays Quirky, the Hasard mascot, on a 128x64 SSD1306 OLED with a GigaDevice
GD32VW553 — the async variant of `quirky`: the OLED runs as a
`hasard-executor` task (N307 platform idle), I2C waits park on EV/ER
interrupts, and timeouts use the HAL SysTimer time driver. It cycles
through three screens — Quirky, a `Hello Hasard!!` message,
inverted Quirky — with a running counter in the top-left corner on every
screen. The counter is the display-path proof-of-life test: every refresh is a
full I2C0 flush, so if the counter freezes (or the screen stays black) the
display/I2C path is broken.

## Wiring

| OLED | GD32VW553 |
|---|---|
| VCC | 3.3 V |
| GND | GND |
| SCL | PA2/I2C0 |
| SDA | PA3/I2C0 |
| LED (onboard) | PC13 (GD32VW553-IOT-V2 style boards) |

The OLED address is `0x3C`. Add external 2.2 kOhm - 4.7 kOhm pull-ups on SCL
and SDA if the module does not already provide them (the HAL enables the weak
internal pull-ups; they may not be enough at 100 kHz on long wires).

## Build

```sh
rustup target add riscv32imafc-unknown-none-elf
cargo build --release --bin quirky-async
rust-objcopy -O binary \
  target/riscv32imafc-unknown-none-elf/release/quirky-async \
  target/riscv32imafc-unknown-none-elf/release/quirky-async.bin
```

## Flash

`./flash.sh` builds the release binary and then needs one flashing path
(the GD32VW553 templates do not assume a specific probe):

1. **GDLink USB drive** (START-style boards with a GDLink probe): the board
   exposes a USB mass-storage drive; copy the binary onto it:

   ```sh
   GD_DRIVE=/media/$USER/<Gigadevice-drive> ./flash.sh
   ```

2. **OpenOCD** with a GDLink, J-Link or CMSIS-DAP probe. Point `OPENOCD_CFG`
   at the interface/target configs of your OpenOCD installation (names vary
   by build; Nuclei RISC-V targets are often `nuclei_n307`):

   ```sh
   OPENOCD_CFG="-f interface/gdlink.cfg -f target/nuclei_n307.cfg" ./flash.sh
   ```

3. **UART ISP via CH340** (boards with a CH340 USB-UART, e.g. GD32VW553-IOT
   style boards): the chip's mask ROM contains a UART bootloader
   (`BOOT0=1`, `BOOT1=0` → boot from ROM at `0x0BF40000`, USART0 on
   PB15/PA8 which is where the CH340 is wired). Set the board's BOOT0 DIP
   switch ON (PC8 high) and BOOT1 OFF (PB1 low), press RESET, then flash
   with [tyutool](https://github.com/tuya/tyutool) (it uploads a RAM loader
   over the ROM, then programs and verifies the image):

   ```sh
   cd my-quirky
   tyutool write -d gd32vw553 -f target/riscv32imafc-unknown-none-elf/release/quirky-async.bin -p /dev/ttyUSB0
   ```

   (`TYUTOOL=1 ./flash.sh` runs exactly this after building.)

   Afterwards set BOOT0 back OFF (PC8 low) and press RESET: the board then
   boots the firmware from internal flash. The official alternative is
   GigaDevice's All-In-One Programmer (Windows).

With no flashing variable set, `flash.sh` still builds the `.bin` and prints
these instructions.

## Serial logs

The GD32VW553 has no USB device peripheral (unlike the ESP32-C3's USB
Serial/JTAG): logs go out over USART0 through the board's CH340
USB-UART bridge at 115200 8N1 (PB15 = TXD, PA8 = RXD):

```sh
screen /dev/ttyUSB0 115200   # Ctrl-A then K to exit
```

You should see the boot banner `Hasard GD32VW553 quirky-async`.
The UART task then echoes every byte you type back (interrupt-driven
RX/TX): type characters in the terminal to test the async UART path
(the blocking `quirky` template instead prints one `frame <n>` line
per OLED refresh). Close the terminal before flashing with tyutool
(same serial port), and reopen it after BOOT0=OFF + RESET.

## Board bring-up assumptions

Hardware-validated on a GD32VW553-IOT-V2 style board (CH340, tyutool ISP
flash): Quirky cycles on the OLED, the counter increments at every screen
change and the onboard LED blinks at 1 Hz — the ECLIC runtime, SysTimer
time driver and async I2C IRQ path all confirmed working on hardware.
Assumptions that held on that board, to re-check on yours:

- The ELF is linked at the internal flash base `0x08000000` (`memory.x`).
  GD32VW553K boards have 2 MB of flash: change `LENGTH = 4M` to `2M` there.
- Input clock = reset-default IRC16M (`INPUT_CLOCK_HZ` in `src/main.rs`),
  used for the I2C TIMING computation (100 kHz). If your startup code changes
  the clock tree, update that constant.
- I2C0 on PA2 (SCL) / PA3 (SDA), AF4 — the pins used by the GD32VW55x SPL
  I2C EEPROM examples. If your board breaks out other I2C pins, change the
  two `Pin::<PORT_A, _>` conversions in `main`.
- Frame timing comes from the SysTimer time driver (200 ms), no busy-wait.
- The HAL I2C driver is AUTOEND (255-byte chunks) with NACK detection; its
  TIMING values are approximated from the input clock, not yet measured on
  a scope. Async waits park on EV/ER interrupts and have no timeout.

Thanks for using the Hasard CLI!

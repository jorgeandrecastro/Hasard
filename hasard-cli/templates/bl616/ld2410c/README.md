# BL616 LD2410C human-presence sensor

Reads LD2410C 24 GHz radar frames on `UART0` and shows target state,
distance and energy on an SSD1306 OLED over `I2C0`.

## Wiring (BL616DK)

| Signal | BL616 pin |
|---|---|
| LD2410C TX → board RX | GPIO22 |
| LD2410C RX → board TX | GPIO21 |
| SSD1306 SCL | GPIO14 |
| SSD1306 SDA | GPIO11 |

On the BL616DK the header pins labelled RX/TX are GPIO22/GPIO21
(Bouffalo SDK `board.c`). Cross the lines: the radar transmits into the
board's RX pin and listens on the board's TX pin. The HAL UART driver
currently supports the GPIO21/GPIO22 pads only; tell us if your board
routes UART0 elsewhere.

The radar streams frames at 256000 baud (factory default); the OLED is at
`0x3C`.

## Layout

- The ELF is linked at the `0xA0000000` XIP flash address. `flash.sh` wraps
  it in a Bouffalo image header and places it in the firmware partition,
  which the BL616 boot2 maps back to `0xA0000000` before jumping to it.
- XCLK/XTAL = 40 MHz (adjust `mhz(40)` in `src/main.rs` if your board
  differs).
- The executor is the E907 platform; the HAL time driver uses TIMER0
  compare (CLIC line 52) and the UART/I2C waits use their CLIC lines.

## Flashing

Disconnect the LD2410C from the RX/TX pins while flashing: the bootloader
uses the same UART, and the radar's traffic breaks the handshake (the
flash tool then reports `IMG LOAD HANDSHAKE FAIL`).

Requires the Bouffalo Lab SDK for `bflb_fw_post_proc`, `flash_prog_cfg.py`
and `BLFlashCommand`:

```bash
BL_SDK_BASE=/path/to/bouffalo_sdk ./flash.sh
```

Thanks for using the Hasard CLI!

# BL616 GC9A01 round LCD

Draws the Quirky sprite once on a GC9A01 240x240 round LCD, then refreshes
a "Hello Hasard!!" line and a running counter every 200 ms on the E907
executor.

## Wiring

This template uses bit-banged SPI so it works on any exposed GPIO pads.
Adjust the pin constants in `src/main.rs` to match your board.

| Signal | BL616 pin (default) |
|---|---|
| GC9A01 SCLK | GPIO10 |
| GC9A01 MOSI (SDA) | GPIO16 |
| GC9A01 CS | GPIO12 |
| GC9A01 DC | GPIO13 |
| GC9A01 RST | GPIO15 |
| GC9A01 BLK | 3V3 (or a GPIO output) |
| GC9A01 VCC/GND | 3V3/GND |

## Flashing

Requires the Bouffalo Lab SDK for `bflb_fw_post_proc`, `flash_prog_cfg.py`
and `BLFlashCommand`:

```bash
BL_SDK_BASE=/path/to/bouffalo_sdk ./flash.sh
```

Thanks for using the Hasard CLI!

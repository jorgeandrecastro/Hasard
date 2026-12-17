# BL616 GC9A01 round LCD

Draws the Quirky sprite once on a GC9A01 240x240 round LCD over SPI0,
then refreshes a "Hello Hasard!!" line and a running counter every 200 ms
on the E907 executor.

## Wiring (BL616DK, SPI0)

| Signal | BL616 pin (default) |
|---|---|
| GC9A01 SCLK | GPIO3 |
| GC9A01 MOSI (SDA) | GPIO1 |
| GC9A01 CS | GPIO2 (driven by the SPI driver) |
| GC9A01 DC | GPIO4 |
| GC9A01 RST | GPIO5 |
| GC9A01 BLK | 3V3 (or a GPIO output) |
| GC9A01 VCC/GND | 3V3/GND |

Uses hardware `Spi0` (1 MHz). Adjust the pin constants / XTAL in `src/main.rs`
for your board.

## Flashing

Requires the Bouffalo Lab SDK for `bflb_fw_post_proc`, `flash_prog_cfg.py`
and `BLFlashCommand`:

```bash
BL_SDK_BASE=/path/to/bouffalo_sdk ./flash.sh
```

Thanks for using the Hasard CLI!

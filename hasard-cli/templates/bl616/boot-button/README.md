# BL616 BOOT button (GPIO IRQ)

Reads the BOOT button (GPIO2, active-high, pull-down) on a BL616DK using
GPIO interrupts (CLIC `GPIO_INT0`) and shows the state on a GC9A01 240x240
round LCD.

- `RELEASED` when the button is not pressed
- `PRESSED` + a counter incremented on each press (rising edge)

## Wiring

GC9A01 (bit-banged SPI, adjust pins in `src/main.rs`):

| Signal | BL616 pin (default) |
|---|---|
| SCLK | GPIO10 |
| MOSI/SDA | GPIO16 |
| CS | GPIO12 |
| DC | GPIO13 |
| RST | GPIO15 |
| BLK | 3V3 |
| VCC/GND | 3V3/GND |

Button: uses the on-board BOOT button (GPIO2). Hold BOOT only after boot
(holding it during reset enters the bootloader).

## Flashing

Requires the Bouffalo Lab SDK:

```bash
BL_SDK_BASE=/path/to/bouffalo_sdk ./flash.sh
```

Thanks for using the Hasard CLI!

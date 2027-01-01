# {{project-name}}

BK7238 irq-tick example for NiceMCU XH-WB3S (Hasard HAL).

## What it does
- Registers the TIMER1 ICU line (`IRQ_TIMER = 8`) and enables the 1 Hz
  periodic interrupt (26 MHz / 26 000 000).
- The IRQ handler clears the TIMER1 W1C flag and increments a tick counter.
- SSD1306 OLED on I2C2 (SCL P24 / SDA P26, addr 0x3C) shows the loop
  heartbeat `hb` (every 500 ms) and the IRQ counter `tk` (every 1 s).
- Toggles LED on P6 every beat and logs `hb`/`tk` on UART2 (TX P0 / RX P1,
  115200 8N1).

## Wiring
| OLED | BK7238 (XH-WB3S) |
|---|---|
| VCC | 3.3 V |
| GND | GND |
| SCL | P24 / I2C2 |
| SDA | P26 / I2C2 |

## Build / flash
Requires `hasard-bk7238-hal` 0.3.0 (or a local path patch during development).

```bash
./flash.sh build
./flash.sh
```

Expected OLED: `BK7238 IRQ TICK`, `hb` incrementing every 500 ms and `tk`
incrementing every second (two `hb` beats per `tk` tick). If `hb` increments
while `tk` stays at 0, the TIMER IRQ is not reaching the dispatcher; the
reset handler installs the IRQ pointer expected by the stock bootloader at
`0x0040_0000` (matching the SDK `intc_init`).

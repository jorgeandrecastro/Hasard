# {{project-name}}

BK7238 async-tick example for NiceMCU XH-WB3S (Hasard HAL).

## What it does
- Uses `hasard_time::Timer::after(500ms)` (real `schedule_wake`, TIMER2 one-shot
  alarm via the shared `IRQ_TIMER` dispatcher).
- A TIMER1 periodic callback (1 Hz, 26 MHz clock) increments a tick counter.
- SSD1306 OLED on I2C2 (SCL P24 / SDA P26, addr 0x3C) shows `beat` (async 500 ms
  wake) and `tk1s` (IRQ 1 Hz counter).
- Toggles LED on P6 every beat and logs to UART2 (TX P0 / RX P1, 115200 8N1).

## Wiring
| OLED | BK7238 (XH-WB3S) |
|---|---|
| VCC | 3.3 V |
| GND | GND |
| SCL | P24 / I2C2 |
| SDA | P26 / I2C2 |

## Build / flash
Requires `hasard-bk7238-hal` 0.4.0 (or a local path patch during development).

```bash
./flash.sh build
./flash.sh
```

Expected OLED: `BK7238 ASYNC`, `beat` increasing every 500 ms and `tk1s`
increasing every second (two beats per `tk1s` tick).

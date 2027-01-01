# {{project-name}}

BK7238 PWM OLED example for NiceMCU XH-WB3S (Hasard HAL).

## What it does
- Fades an external LED with PWM (1 kHz, duty 0..100%) on P7, then P8, then P9.
- Shows the active pin/mapping on SSD1306 OLED (I2C2 SCL P24 / SDA P26, addr 0x3C).
- Logs to UART2 (TX P0 / RX P1, 115200 8N1). Keeps internal P6 LED off.

## Wiring
| Signal | BK7238 (XH-WB3S) |
|---|---|
| OLED VCC | 3.3 V |
| OLED GND | GND |
| OLED SCL | P24 |
| OLED SDA | P26 |
| LED + (through 330 ohm) | 3.3 V |
| LED - | P7 (then move to P8 / P9) |

## PWM mapping (validated on XH-WB3S)
- P7 PWM1: func 0, group 0, CH1, mode 1
- P8 PWM2: func 0, group 1, CH0, mode 1
- P9 PWM3: func 0, group 1, CH1, mode 1
- P6 PWM0: func 1, group 0, CH0, mode 1 (internal LED, active-low)

Timing: prescaler 25 (1 MHz tick), period 1000, `t1=0,t2=duty,t3=0,t4=period`.

## Build / flash
```bash
./flash.sh build
./flash.sh
```

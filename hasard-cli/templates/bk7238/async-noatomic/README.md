# {{project-name}} (BK7238 / XH-WB3S)

Async multitask demo for BK7238 using `hasard-executor-noatomic`.

- Task 1 (OLED + UART2): SSD1306 on I2C2 shows Quirky / "Hello Hasard!!" and a `tick` counter.
- Task 2 (PWM): fades an external LED on P7 (PWM1) at 1 kHz.
- Uses real `Timer::after()` wakes (`hasard-bk7238-hal` time driver, TIMER2 one-shot).

## Wiring (NiceMCU XH-WB3S)

- OLED SCL: P24
- OLED SDA: P26
- OLED VCC/GND: 3V3/GND
- UART2 logs: P0 TX, P1 RX, 115200 8N1
- External PWM LED: P7 (through resistor) / GND

## Build / flash

```bash
./flash.sh build
./flash.sh        # flash (BK7238 download mode, UART1)
```

Requires nightly Rust (`rust-src`) and `ltchiptool` (`pipx run ltchiptool ...`).

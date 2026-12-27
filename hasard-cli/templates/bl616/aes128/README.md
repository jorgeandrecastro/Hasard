# {{project-name}}

AES-128 hardware accelerator demo for Bouffalo Lab BL616 (SEC_ENG), showing NIST ECB/CBC vectors on SSD1306.

## Wiring (OLED)
SCL=GPIO14 SDA=GPIO11 VCC=3V3 GND=GND (addr 0x3C).

## Build
```sh
cargo build --release
```

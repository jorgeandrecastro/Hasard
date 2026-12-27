# {{project-name}}

BL616 SEC_ENG crypto via portable `hasard-crypto` traits (SHA-256 + AES-128-GCM + TRNG) on SSD1306.

## Wiring (OLED)
SCL=GPIO14 SDA=GPIO11 VCC=3V3 GND=GND (addr 0x3C).

## Build
```sh
cargo build --release
```

# {{project-name}}

SHA-256 hardware accelerator demo for Bouffalo Lab BL616, using SEC_ENG via `hasard-bl61x-hal`.

Computes NIST SHA-256 vectors (empty, "abc", 448-bit long) and shows `OK/BAD` on a 128x64 SSD1306.

## Wiring (OLED)

| OLED | BL616 |
|---|---|
| VCC | 3.3 V |
| GND | GND |
| SCL | GPIO14 |
| SDA | GPIO11 |

## Build

```sh
cargo build --release
```

# {{project_name}} (Pico 2 / RP2350, RC522 RFID + SSD1306)

Reads MIFARE/ISO14443A card UID with `hasard-rfid-rc522` and shows it on SSD1306.

## Wiring

- SSD1306 (I2C0): `SDA=GP4`, `SCL=GP5`, `3V3`, `GND`
- RC522 (SPI0, 3.3V only):
  - `SCK=GP18`, `MOSI=GP19`, `MISO=GP16`, `SDA/CS=GP17`
  - `RST` -> `3V3` (or hold high)
  - `3.3V`, `GND` (never 5V)

## Build

```bash
RISCV_RT_BASE_ISA=rv32i RISCV_RT_LLVM_ARCH_PATCH=1 cargo build --release
```

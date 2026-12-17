# {{project_name}}

BL616 (`{{board_name}}`) standalone flame-sensor template (SSD1306 OLED).

## What it does

- Reads an analog flame sensor (`AO`) with the BL616 GPADC.
- Shows `raw`, ambient baseline, and flame level (`0..1000`) on a 128x64 SSD1306.
- Boots with a short ambient calibration: start with **no flame** in front of the sensor.

## Wiring (BL616DK)

| Flame sensor | BL616 pin | Notes |
|---|---|---|
| `AO` | `GPIO12` | ADC CH6 (`ADC_0_CH6`). |
| `VCC` | `3V3` | 3.3V module power. |
| `GND` | `GND` | Common ground. |
| `DO` | (optional) | Not used by this template. |

| SSD1306 | BL616 pin | Notes |
|---|---|---|
| `SCL` | `GPIO14` | I2C0 SCL. |
| `SDA` | `GPIO11` | I2C0 SDA. |
| `VCC` | `3V3` | 3.3V. |
| `GND` | `GND` | Common ground. |

Adjust `FLAME_PIN` in `src/main.rs` if you use another ADC-capable pin.

## Build

```sh
cargo build --release --target riscv32imafc-unknown-none-elf
```

## Flash

```sh
BL_SDK_BASE=/home/drew0670/projets/bouffalo_sdk ./flash.sh
```

Set `BL_SDK_BASE` to your Bouffalo SDK path. The script uses `tools/bflb_tools/bouffalo_flash_cube/utils/flash_tools`.

# {{project_name}}

BL616 (`{{board_name}}`) standalone DMA + watchdog + SSD1306 template.

## What it does

- Runs a DMA0 memory-to-memory copy (`dma::Dma` / `copy_mem`) and shows the result on a 128x64 SSD1306.
- Starts the watchdog (`wdg::Watchdog`, ~3s reset) and feeds it every loop.
- Use this to validate the BL616 DMA and WDT HAL drivers.

## Wiring (BL616DK)

| SSD1306 | BL616 pin | Notes |
|---|---|---|
| `SCL` | `GPIO14` | I2C0 SCL. |
| `SDA` | `GPIO11` | I2C0 SDA. |
| `VCC` | `3V3` | 3.3V. |
| `GND` | `GND` | Common ground. |

## Build

```sh
cargo build --release --target riscv32imafc-unknown-none-elf
```

## Flash

```sh
BL_SDK_BASE=/home/drew0670/projets/bouffalo_sdk ./flash.sh
```

Set `BL_SDK_BASE` to your Bouffalo SDK path.

## Watchdog test

The watchdog is fed every 500 ms. To verify reset behaviour, comment out the
`wdg.feed();` line in `src/main.rs`: the board should reset after ~3 seconds.

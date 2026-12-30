## Blinky

cargo build \
  --manifest-path examples/esp32-c3-blinky/Cargo.toml \
  --target riscv32imc-unknown-none-elf \
  --bin async_timer

espflash flash --monitor \
  examples/esp32-c3-blinky/target/riscv32imc-unknown-none-elf/debug/async_timer

## hasard-ssd1306 example

cargo build --release \
  --manifest-path examples/esp32-c3-blinky/Cargo.toml \
  --target riscv32imc-unknown-none-elf \
  --bin ssd1306

## BMP280 example

cargo build --release \
  --manifest-path examples/esp32-c3-blinky/Cargo.toml \
  --target riscv32imc-unknown-none-elf \
  --bin bmp280_oled

espflash flash --monitor \
  examples/esp32-c3-blinky/target/riscv32imc-unknown-none-elf/release/bmp280_oled

## BMP280 stress test

cargo build --release \
  --manifest-path examples/esp32-c3-blinky/Cargo.toml \
  --target riscv32imc-unknown-none-elf \
  --bin bmp280_oled_test_solidity

espflash flash --monitor \
  examples/esp32-c3-blinky/target/riscv32imc-unknown-none-elf/release/bmp280_oled_test_solidity

## ld2410c

cargo build --release \
  --manifest-path examples/esp32-c3-blinky/Cargo.toml \
  --target riscv32imc-unknown-none-elf \
  --bin ld2410c

espflash flash --monitor \
  examples/esp32-c3-blinky/target/riscv32imc-unknown-none-elf/release/ld2410c

## uart_loopback solidity test for UART

cargo build --release \
  --manifest-path examples/esp32-c3-blinky/Cargo.toml \
  --target riscv32imc-unknown-none-elf \
  --bin uart_loopback

espflash flash --monitor \
  examples/esp32-c3-blinky/target/riscv32imc-unknown-none-elf/release/uart_loopback

cargo build --release \
  --manifest-path examples/esp32-c3-blinky/Cargo.toml \
  --target riscv32imc-unknown-none-elf \
  --bin uart_loopback \
  --features uart-irq

espflash flash --monitor \
  examples/esp32-c3-blinky/target/riscv32imc-unknown-none-elf/release/uart_loopback

## spi_loopback

cd hasard-esp32-c3-hal
cargo build --release \
  --manifest-path examples/esp32-c3-blinky/Cargo.toml \
  --target riscv32imc-unknown-none-elf \
  --bin spi_loopback

espflash flash --monitor \
  examples/esp32-c3-blinky/target/riscv32imc-unknown-none-elf/release/spi_loopback

Connect **GPIO7 (`MOSI`)** to **GPIO2 (`MISO`)** and use **GPIO6** as clock.
The test covers modes 0 to 3 at 1, 4, 10, 20 and 40 MHz, with lengths from 1 to
200 bytes. It also checks in-place transfers, `write`/`flush`, the single
instance, `Drop` and TX-only mode.

## GC9A01 SPI display

Binary: `gc9a01`. SPI **mode 0**, **MSB first**, initial speed `10_000_000` Hz.
The bus uses `new_tx_only`: no MISO pin is needed. `SCL` and `SDA` are the SPI
clock and data output, not I2C.

| GC9A01 pin | ESP32-C3 connection |
|---|---|
| `SCL` / `SCK` | GPIO2 (SPI clock) |
| `SDA` / `MOSI` | GPIO3 (SPI data output) |
| `CS` | GPIO8 (chip select, active low) |
| `DC` | GPIO9 (data/command: low command, high data) |
| `RST` / `RES` | GPIO10 (reset, active low) |
| `GND` | GND |
| `VCC` | Power according to module datasheet; commonly 3.3 V or 5 V with onboard regulator |

`DIN` on some modules corresponds to `SDA`. If the module has no `BL` / `LED`
pin, no backlight wiring is needed. If it has `BL` / `BLK`, connect it according
to the module datasheet. `GPIO4` is only a diagnostic blink output in this
example, not a GC9A01 pin. Replace GPIO numbers with your actual wiring.

```sh
cd hasard-esp32-c3-hal

cargo build --release \
  --manifest-path examples/esp32-c3-blinky/Cargo.toml \
  --target riscv32imc-unknown-none-elf \
  --bin gc9a01

espflash flash --monitor \
  examples/esp32-c3-blinky/target/riscv32imc-unknown-none-elf/release/gc9a01
```

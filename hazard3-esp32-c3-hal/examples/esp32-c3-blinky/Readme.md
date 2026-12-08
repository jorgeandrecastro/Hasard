## Blinky

cargo build \
  --manifest-path examples/esp32-c3-blinky/Cargo.toml \
  --target riscv32imc-unknown-none-elf \
  --bin async_timer


espflash flash --monitor \
  examples/esp32-c3-blinky/target/riscv32imc-unknown-none-elf/debug/async_timer



## hazard-ssd1306 exemple 

cargo build --release \
  --manifest-path examples/esp32-c3-blinky/Cargo.toml \
  --target riscv32imc-unknown-none-elf \
  --bin ssd1306



## BMP280 exemple 


cargo build --release \
  --manifest-path examples/esp32-c3-blinky/Cargo.toml \
  --target riscv32imc-unknown-none-elf \
  --bin bmp280_oled

espflash flash --monitor \
  examples/esp32-c3-blinky/target/riscv32imc-unknown-none-elf/release/bmp280_oled


## Bmp280 stress test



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

  espflash flash --monitor   examples/esp32-c3-blinky/target/riscv32imc-unknown-none-elf/release/ld2410c


## uart_loopback solidity test for uart 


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
  examples/esp32-c3-blinky/target/riscv32imc-unknown-none-elf/release/uart_loopbac

## SPI loopback
cd hazard3-esp32-c3-hal
cargo build --release \
  --manifest-path examples/esp32-c3-blinky/Cargo.toml \
  --target riscv32imc-unknown-none-elf \
  --bin spi_loopback

espflash flash --monitor \
  examples/esp32-c3-blinky/target/riscv32imc-unknown-none-elf/release/spi_loopback

## GC9A01 SPI display

Binary: `gc9a01`. SPI **mode 0**, **MSB first**, **10 MHz**. No `MISO`
connection is needed. `SCL` and `SDA` are SPI, not I2C. `Spi2` receives a free
`miso` GPIO number (GPIO7 here), but nothing is connected to it.

| GC9A01 pin | ESP32-C3 connection |
|---|---|
| `SCL` | GPIO2 |
| `SDA` / `MOSI` | GPIO3 |
| `CS` | GPIO8 |
| `DC` | GPIO9 |
| `RST` / `RES` | GPIO10 |
| `GND` | GND |
| `VCC` | Power according to the module datasheet |

If the module has `BL` / `LED`, connect backlight according to its datasheet;
this example does not use it. Replace GPIO numbers with your actual wiring.

```sh
cd hazard3-esp32-c3-hal

cargo build --release \
  --manifest-path examples/esp32-c3-blinky/Cargo.toml \
  --target riscv32imc-unknown-none-elf \
  --bin gc9a01

espflash flash --monitor \
  examples/esp32-c3-blinky/target/riscv32imc-unknown-none-elf/release/gc9a01
```

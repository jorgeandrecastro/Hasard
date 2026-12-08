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

## spi_loopback
cd hazard3-esp32-c3-hal
cargo build --release \
  --manifest-path examples/esp32-c3-blinky/Cargo.toml \
  --target riscv32imc-unknown-none-elf \
  --bin spi_loopback

espflash flash --monitor \
  examples/esp32-c3-blinky/target/riscv32imc-unknown-none-elf/release/spi_loopback

Relier **GPIO7 (`MOSI`)** a **GPIO2 (`MISO`)** et utiliser **GPIO6** comme
horloge. Le test passe les modes 0 a 3 a 1, 4, 10, 20 et 40 MHz, avec des
longueurs de 1 a 200 octets. Il verifie aussi les transferts in-place,
`write`/`flush`, l'instance unique, `Drop` et le mode TX-only.

## GC9A01 SPI display

Binary: `gc9a01`. SPI **mode 0**, **MSB first**, vitesse initiale
`10_000_000` Hz. Le bus utilise `new_tx_only` : aucune broche MISO n'est
necessaire. `SCL` et `SDA` sont le clock SPI et la sortie de donnees, pas I2C.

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
cd hazard3-esp32-c3-hal

cargo build --release \
  --manifest-path examples/esp32-c3-blinky/Cargo.toml \
  --target riscv32imc-unknown-none-elf \
  --bin gc9a01

espflash flash --monitor \
  examples/esp32-c3-blinky/target/riscv32imc-unknown-none-elf/release/gc9a01
```



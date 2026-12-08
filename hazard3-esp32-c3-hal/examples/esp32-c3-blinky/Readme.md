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
  --bin  spi_loopback

    espflash flash --monitor \
  examples/esp32-c3-blinky/target/riscv32imc-unknown-none-elf/release/spi_loopback


## gc9a01

cargo build --release \
  --manifest-path examples/esp32-c3-blinky/Cargo.toml \
  --target riscv32imc-unknown-none-elf \
  --bin  gc9a01



  espflash flash --monitor \
  examples/esp32-c3-blinky/target/riscv32imc-unknown-none-elf/release/gc9a01




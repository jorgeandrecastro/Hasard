# {{project-name}}

GD32VW553 ADC demo: reads the internal temperature sensor and Vrefint
channels and prints them over UART0 every 500 ms. No external hardware
needed (onboard LED PC13 blinks as a heartbeat).

## Serial output

USART0 via the board's CH340 (PB15 = TXD, PA8 = RXD), 115200 8N1:

```sh
stty -F /dev/ttyUSB0 115200 raw -echo
cat /dev/ttyUSB0
```

Expected (values depend on your chip/board):

```
Hasard GD32VW553 adc-temp
temp_raw=1450 (25.0 C) vref_raw=1480 (1192 mV)
...
```

`vref_raw` converted with the nominal 3.3 V reference should land
near 1200 mV (Vrefint typical) — a quick sanity check that the ADC
clocking and conversions are sane. The temperature uses the SPL
example formula `(1.43 - raw*3.3/4096)*1000/4.3 + 25` °C; treat it as
indicative (±several °C, uncalibrated per chip).

## Build

```sh
rustup target add riscv32imafc-unknown-none-elf
cargo build --release --bin adc-temp
```

## Flash

```sh
# switches BOOT0=ON / BOOT1=OFF + RESET, then:
TYUTOOL=1 ./flash.sh
# switches BOOT0=OFF + RESET
# direct form:
tyutool write -d gd32vw553 -f target/riscv32imafc-unknown-none-elf/release/adc-temp.bin -p /dev/ttyUSB0
```

Close the serial terminal before flashing (same port), reopen it after
BOOT0=OFF + RESET.

Thanks for using the Hasard CLI!

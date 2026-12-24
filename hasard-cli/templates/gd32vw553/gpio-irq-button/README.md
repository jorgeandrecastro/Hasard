# {{project-name}}

EXTI button demo on a GD32VW553: a 3-pin ON/OFF switch on PA2 toggles
the onboard LED (PC13) and prints `button!` over UART0. The wait is
interrupt-driven (ECLIC EXTI line, routed by SYSCFG).

## Wiring

```
PA2 (pin header) ◀── switch common (middle pin)
                       ├── one side -> GND
                       └── other side -> 3.3 V
```

No pull-up/down resistor needed (the switch drives the level). UART0
logs go over the board's CH340 (PB15 = TXD, PA8 = RXD) at 115200 8N1:

```sh
stty -F /dev/ttyUSB0 115200 raw -echo
cat /dev/ttyUSB0
```

Expected: banner, then one `button!` line per switch toggle, LED
toggling in sync.

## Build

```sh
rustup target add riscv32imafc-unknown-none-elf
cargo build --release --bin gpio-irq-button
```

## Flash

```sh
# switches BOOT0=ON / BOOT1=OFF + RESET (normal ISP entry), then:
TYUTOOL=1 ./flash.sh
# switches BOOT0=OFF + RESET
# direct form:
tyutool write -d gd32vw553 -f target/riscv32imafc-unknown-none-elf/release/gpio-irq-button.bin -p /dev/ttyUSB0
```

Close the serial terminal before flashing (same port), reopen it
after BOOT0=OFF + RESET.

## Adapting to your button

This template uses PA2 with `Pull::None` + rising edge (3-pin switch
driving 3.3 V). For a push-button to GND use `Pull::Up` +
`wait_for_falling_edge()` on the chosen pin (e.g. the board's user
button, if present — the GD32VW553-IOT-V2 eval KEY is PA0, but pinout
varies by board revision). To use both edges of a 3-pin switch, wait
for `rising` then `falling` in turn.

Thanks for using the Hasard CLI!

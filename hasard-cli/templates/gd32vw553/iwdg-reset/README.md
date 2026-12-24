# {{project-name}}

Free-watchdog (FWDGT) demo on a GD32VW553: prints the latched reset
cause flags over UART0, feeds the watchdog while the onboard LED
blinks, then deliberately stops feeding so the watchdog resets the
chip (~8 s later) — the next boot banner shows `fwdgt=1`.

## Wiring

No extra wiring: onboard LED (PC13) + UART0 logs via the board's CH340
(PB15 = TXD, PA8 = RXD):

```sh
stty -F /dev/ttyUSB0 115200 raw -echo
cat /dev/ttyUSB0
```

Expected output:

```
Hasard GD32VW553 iwdg-reset
reset flags: por=1 sw=0 fwdgt=0 wwdgt=0 lp=0
watchdog armed (~8s): feeding for 5s...
tick 0 (fed)
...
tick 9 (fed)
stopping feed: watchdog reset expected
Hasard GD32VW553 iwdg-reset
reset flags: por=0 sw=0 fwdgt=1 wwdgt=0 lp=0
...
```

(The reset repeats forever: each boot re-arms, feeds for 5 s, then lets
the watchdog fire.)

## Build

```sh
rustup target add riscv32imafc-unknown-none-elf
cargo build --release --bin iwdg-reset
```

## Flash

```sh
# switches BOOT0=ON / BOOT1=OFF + RESET, then:
TYUTOOL=1 ./flash.sh
# switches BOOT0=OFF + RESET
# direct form:
tyutool write -d gd32vw553 -f target/riscv32imafc-unknown-none-elf/release/iwdg-reset.bin -p /dev/ttyUSB0
```

Close the serial terminal before flashing (same port), reopen it after
BOOT0=OFF + RESET.

## Notes

- Once started, the FWDGT cannot be stopped (hardware behaviour); the
  only way out is reset. Timeout ≈ prescaler × (reload+1) / 32 kHz.
- Reset-cause flags are cleared (`RSTFC`) right after printing so each
  boot reports only its own cause.

Thanks for using the Hasard CLI!

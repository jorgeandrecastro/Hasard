# {{project-name}}

Native `hasard-rtos` smoke for GD32VW553 (no SDK/FreeRTOS).

- 2 tasks (LED + UART log)
- mutex-protected counter
- tick/time progression (`now_ms` / `now_ticks`)

Board assumptions (GD32VW553-IOT-V2 style, same as `hasard-gd32vw553-hal` examples):
- LED: PC13 (active-low on many boards)
- UART log: UART1 TX PB15 AF7, 115200 8N1
- Flash: CH340 ISP via `tyutool`

## Build and flash

```sh
rustup target add riscv32imafc-unknown-none-elf
./flash.sh
```

Or manually:

```sh
cargo build --release
riscv64-unknown-elf-objcopy -O binary target/riscv32imafc-unknown-none-elf/release/{{project-name}} target/riscv32imafc-unknown-none-elf/release/{{project-name}}.bin
tyutool write -d gd32vw553 -p /dev/ttyUSB0 -b 115200 -s 0x08000000 -f target/riscv32imafc-unknown-none-elf/release/{{project-name}}.bin
```

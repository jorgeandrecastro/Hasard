# {{project-name}}

Native `hasard-rtos` smoke for RP2350 (Pico 2, Hazard3 RISC-V core, no SDK/FreeRTOS).

- 2 tasks (LED + heartbeat counter)
- mutex-protected counter
- tick/time progression (`now_ms` / `now_ticks`)

## Build and flash

```sh
rustup target add riscv32imac-unknown-none-elf
./flash.sh
```

The script builds in release mode, converts the binary to UF2 (RP2350 RISC-V) and flashes it with `picotool` (Pico in BOOTSEL mode).

Default LED: GPIO25 (onboard LED on Pico 2).

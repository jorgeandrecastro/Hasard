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

Le script build en release, convertit en UF2 (RP2350 RISC-V) et flash via `picotool` (Pico en BOOTSEL).

LED par défaut : GPIO25 (LED onboard Pico 2).

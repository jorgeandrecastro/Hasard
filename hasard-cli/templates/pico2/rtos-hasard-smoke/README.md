# {{project-name}}

Native `hasard-rtos` smoke for RP2350 (Pico 2, Hazard3 RISC-V core, no SDK/FreeRTOS).

- 2 tasks (LED + heartbeat counter)
- mutex-protected counter
- tick/time progression (`now_ms` / `now_ticks`)

## Build and flash

```sh
rustup target add riscv32imac-unknown-none-elf
cargo build --release
# or with elf2uf2-rs runner configured:
cargo run --release
```

Default LED is GPIO25 (Pico 2 onboard LED).

# {{project-name}}

Native `hasard-rtos` smoke for ESP32-C3 (no SDK/FreeRTOS).

- 2 tasks (LED + log)
- mutex-protected counter
- tick/time progression (`now_ms` / `now_ticks`)

## Build and flash

```sh
rustup target add riscv32imc-unknown-none-elf
cargo build --release --target riscv32imc-unknown-none-elf
espflash flash --monitor target/riscv32imc-unknown-none-elf/release/{{project-name}}
```

Default LED is GPIO8 (ESP32-C3-DevKit onboard LED; strapping pin).

#!/usr/bin/env bash
set -euo pipefail
PORT="${PORT:-/dev/ttyUSB0}"
cargo build --release
riscv64-unknown-elf-objcopy -O binary target/riscv32imafc-unknown-none-elf/release/{{project-name}} target/riscv32imafc-unknown-none-elf/release/{{project-name}}.bin
tyutool write -d gd32vw553 -p "$PORT" -b 115200 -s 0x08000000 -f target/riscv32imafc-unknown-none-elf/release/{{project-name}}.bin

#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
cargo build --release
rust-objcopy -O binary target/riscv32imac-unknown-none-elf/release/i2c-irq-ssd1306 target/riscv32imac-unknown-none-elf/release/i2c-irq-ssd1306.bin
wchisp flash target/riscv32imac-unknown-none-elf/release/i2c-irq-ssd1306.bin

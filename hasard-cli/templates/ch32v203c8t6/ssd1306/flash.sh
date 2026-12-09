#!/usr/bin/env bash
set -euo pipefail

TARGET=riscv32imac-unknown-none-elf
ELF=target/$TARGET/release/ssd1306
BIN=target/$TARGET/release/ssd1306.bin

cargo build --release --target "$TARGET" --bin ssd1306
rust-objcopy -O binary "$ELF" "$BIN"
wchisp probe
wchisp flash "$BIN"

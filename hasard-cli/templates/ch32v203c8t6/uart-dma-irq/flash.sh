#!/usr/bin/env bash
set -euo pipefail

TARGET=riscv32imac-unknown-none-elf
BIN_NAME={{project_name}}
ELF=target/$TARGET/release/$BIN_NAME
BIN=target/$TARGET/release/$BIN_NAME.bin

cargo build --release --target "$TARGET" --bin "$BIN_NAME"
rust-objcopy -O binary "$ELF" "$BIN"
if ! wchisp flash "$BIN"; then
    cat >&2 <<'EOF'

WCHISP detected the USB device but the bootloader did not answer the first command.
Set BOOT0/BOOT to bootloader mode, press RESET, keep BOOT asserted while RESET
is released, reconnect only if needed, then retry ./flash.sh.

Also use a direct USB 2.0 port/cable and close any other WCH/CH32 flashing tools.
EOF
    exit 1
fi

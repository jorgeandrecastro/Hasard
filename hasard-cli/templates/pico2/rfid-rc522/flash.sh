#!/usr/bin/env bash
set -Eeuo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")"
export PATH="$PATH:$HOME/.cargo/bin"

TARGET="riscv32imac-unknown-none-elf"
BINARY_NAME="{{project_name}}"
TARGET_PATH="${CARGO_TARGET_DIR:-target}/$TARGET/release/$BINARY_NAME"
UF2_NAME="{{project_name}}.uf2"

for command in cargo picotool sudo; do
    if ! command -v "$command" >/dev/null 2>&1; then
        echo "Required command not found: $command" >&2
        exit 1
    fi
done

echo "Building Pico 2 firmware..."
RISCV_RT_BASE_ISA=rv32i RISCV_RT_LLVM_ARCH_PATCH=1 cargo build --release --target "$TARGET"

if [[ ! -s "$TARGET_PATH" ]]; then
    echo "ELF not found: $TARGET_PATH" >&2
    exit 1
fi

echo "Converting ELF to UF2..."
picotool uf2 convert "$TARGET_PATH" -t elf "$UF2_NAME" --family rp2350-riscv

if [[ ! -s "$UF2_NAME" ]]; then
    echo "UF2 generation failed: $UF2_NAME" >&2
    exit 1
fi

echo "Flashing Pico 2 (BOOTSEL)..."
sudo picotool load "$UF2_NAME" -x
echo "Firmware successfully flashed."

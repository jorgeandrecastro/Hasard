#!/usr/bin/env bash
set -Eeuo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")"

# BL616 images need the Bouffalo boot2 / bootheader layout. The required tools
# (bflb_fw_post_proc, flash_prog_cfg.py and BLFlashCommand) ship with the
# Bouffalo Lab SDK, not with this project.
# https://github.com/bouffalolab/bouffalo_sdk
if [[ -z "${BL_SDK_BASE:-}" ]]; then
    cat >&2 <<'EOF'
BL_SDK_BASE is not set.

This project needs the Bouffalo Lab SDK to flash a BL616:
https://github.com/bouffalolab/bouffalo_sdk

Clone it, then run:
  BL_SDK_BASE=/path/to/bouffalo_sdk ./flash.sh
EOF
    exit 1
fi

BL_SDK_BASE="${BL_SDK_BASE%/}"
BOARD="${BOARD:-bl616dk}"
PORT="${PORT:-/dev/ttyACM0}"
BAUDRATE="${BAUDRATE:-2000000}"
TARGET="riscv32imafc-unknown-none-elf"
# Binary target: the [[bin]] name from Cargo.toml (override with BINARY_NAME).
if [[ -z "${BINARY_NAME:-}" ]]; then
    BINARY_NAME="$(awk '/^\[\[bin\]\]/{f=1} f && /^name = /{gsub(/[ "\047]/, "", $3); print $3; exit}' Cargo.toml)"
fi
if [[ -z "$BINARY_NAME" ]]; then
    echo "Could not determine the binary name from Cargo.toml (set BINARY_NAME)." >&2
    exit 1
fi
FLASH_DIR="${FLASH_DIR:-${CARGO_TARGET_DIR:-target}/bl616-flash}"

BOARD_DIR="$BL_SDK_BASE/bsp/board/$BOARD"
CONFIG_DIR="$BOARD_DIR/config"
POST_PROC="$BL_SDK_BASE/tools/bflb_tools/bflb_fw_post_proc/bflb_fw_post_proc-ubuntu"
FLASH_CFG_TOOL="$BL_SDK_BASE/tools/bflb_tools/flash_prog_cfg.py"
FLASH_TOOL="$BL_SDK_BASE/tools/bflb_tools/bouffalo_flash_cube/BLFlashCommand-ubuntu"
PARTITION_TABLE="${PARTITION_TABLE:-$CONFIG_DIR/partition_cfg_4M.toml}"
DTS="${DTS:-$CONFIG_DIR/bl_factory_params_IoTKitA_auto.dts}"

if [[ ! -d "$BOARD_DIR" ]]; then
    echo "Bouffalo SDK board not found: $BOARD_DIR" >&2
    echo "Set BOARD to a board directory under $BL_SDK_BASE/bsp/board." >&2
    exit 1
fi

for tool in "$POST_PROC" "$FLASH_CFG_TOOL" "$FLASH_TOOL"; do
    if [[ ! -f "$tool" ]]; then
        echo "Required Bouffalo SDK tool not found: $tool" >&2
        echo "Check BL_SDK_BASE and use a recent Bouffalo Lab SDK." >&2
        exit 1
    fi
done

if [[ ! -f "$PARTITION_TABLE" ]]; then
    echo "Partition table not found: $PARTITION_TABLE" >&2
    echo "Set PARTITION_TABLE to the table used by your board (for example 2M or 4M)." >&2
    exit 1
fi
if [[ ! -f "$DTS" ]]; then
    echo "Device tree not found: $DTS" >&2
    echo "Set DTS to the board configuration used by your board." >&2
    exit 1
fi

if [[ -z "${BOOT2:-}" ]]; then
    shopt -s nullglob
    boot2_candidates=("$BOARD_DIR"/builtin_imgs/boot2_bl616_isp_*.bin)
    shopt -u nullglob
    if ((${#boot2_candidates[@]} == 0)); then
        echo "No BL616 boot2 image found under $BOARD_DIR/builtin_imgs." >&2
        echo "Set BOOT2 to the boot2 image used by your board." >&2
        exit 1
    fi
    BOOT2="$(printf '%s\n' "${boot2_candidates[@]}" | sort -V | tail -n 1)"
fi
if [[ ! -f "$BOOT2" ]]; then
    echo "Boot2 image not found: $BOOT2" >&2
    exit 1
fi

for command in cargo python3; do
    if ! command -v "$command" >/dev/null 2>&1; then
        echo "Required command not found: $command" >&2
        exit 1
    fi
done

OBJCOPY=""
for candidate in riscv64-unknown-elf-objcopy rust-objcopy llvm-objcopy; do
    if command -v "$candidate" >/dev/null 2>&1; then
        OBJCOPY="$candidate"
        break
    fi
done
if [[ -z "$OBJCOPY" ]]; then
    echo "Need riscv64-unknown-elf-objcopy, rust-objcopy or llvm-objcopy in PATH." >&2
    exit 1
fi

echo "Building BL616 firmware..."
cargo build --release --target "$TARGET" --bin "$BINARY_NAME"

TARGET_DIR="${CARGO_TARGET_DIR:-target}"
if [[ "$TARGET_DIR" != /* ]]; then
    TARGET_DIR="$(pwd)/$TARGET_DIR"
fi
ELF="$TARGET_DIR/$TARGET/release/$BINARY_NAME"
if [[ ! -s "$ELF" ]]; then
    echo "ELF not found: $ELF" >&2
    exit 1
fi

if [[ "$FLASH_DIR" != /* ]]; then
    FLASH_DIR="$(pwd)/$FLASH_DIR"
fi
mkdir -p "$FLASH_DIR"
RAW_BIN="$FLASH_DIR/$BINARY_NAME.bin"

echo "Converting ELF to raw binary..."
"$OBJCOPY" -O binary "$ELF" "$RAW_BIN"

if [[ "$PARTITION_TABLE" != /* ]]; then
    PARTITION_TABLE="$(pwd)/$PARTITION_TABLE"
fi
if [[ "$DTS" != /* ]]; then
    DTS="$(pwd)/$DTS"
fi
if [[ "$BOOT2" != /* ]]; then
    BOOT2="$(pwd)/$BOOT2"
fi

cd "$FLASH_DIR"
echo "Adding the Bouffalo bootheader (Bouffalo Lab SDK required)..."
"$POST_PROC" \
    --chipname=bl616 \
    --brdcfgdir="$CONFIG_DIR" \
    --imgfile="$RAW_BIN" \
    --boot2file="$BOOT2" \
    --ptfile="$PARTITION_TABLE" \
    --dtsfile="$DTS"

BOOT2_NAME="$(basename "$BOOT2")"
if [[ ! -f "$BOOT2_NAME" || ! -f partition.bin ]]; then
    echo "The Bouffalo image step did not produce boot2/partition files." >&2
    exit 1
fi

echo "Generating the flash configuration..."
if ! python3 "$FLASH_CFG_TOOL" \
    --partition-table "$PARTITION_TABLE" \
    --output flash_prog_cfg.ini \
    --application "$RAW_BIN" \
    --standard \
    --boot2 "$BOOT2_NAME" \
    --partition-bin partition.bin; then
    cat >&2 <<'EOF'

Could not generate flash_prog_cfg.ini.
The Bouffalo SDK flash config generator needs the Python 'toml' module:
  python3 -m pip install --user toml
EOF
    exit 1
fi

if [[ -t 0 ]]; then
    read -r -p "Hold BOOT, press RESET, release BOOT, then press Enter to flash... " _
fi

echo "Flashing $BINARY_NAME on $PORT at $BAUDRATE baud..."
if ! "$FLASH_TOOL" \
    --interface=uart \
    --baudrate="$BAUDRATE" \
    --port="$PORT" \
    --chipname=bl616 \
    --cpu_id= \
    --config="$FLASH_DIR/flash_prog_cfg.ini"; then
    cat >&2 <<EOF

Flashing failed. Check:
  - BOOT/reset sequence and serial port ($PORT)
  - serial permissions (add your user to the dialout group on Linux)
  - BOARD, PARTITION_TABLE, DTS and BOOT2 match your board and flash size
  - if BLFlashCommand reports CONFIG FILE NOT FOUND, use the full SDK tree
EOF
    exit 1
fi

echo "Firmware successfully flashed."

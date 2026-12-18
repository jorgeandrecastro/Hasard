#!/usr/bin/env bash
set -Eeuo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"
if [[ -z "${BL_SDK_BASE:-}" ]]; then
  echo "BL_SDK_BASE is not set. Clone https://github.com/bouffalolab/bouffalo_sdk and run: BL_SDK_BASE=/path/to/bouffalo_sdk ./flash.sh" >&2
  exit 1
fi
BL_SDK_BASE="${BL_SDK_BASE%/}"; BOARD="${BOARD:-bl616dk}"; PORT="${PORT:-/dev/ttyACM0}"; BAUDRATE="${BAUDRATE:-2000000}"; TARGET="riscv32imafc-unknown-none-elf"
BINARY_NAME="$(awk '/^\[\[bin\]\]/{f=1} f && /^name = /{gsub(/[ "\047]/, "", $3); print $3; exit}' Cargo.toml 2>/dev/null || true)"
if [[ -z "$BINARY_NAME" ]]; then BINARY_NAME="$(awk -F'"' '/^name *=/{print $2; exit}' Cargo.toml)"; fi
TARGET_DIR="${CARGO_TARGET_DIR:-target}"; [[ "$TARGET_DIR" != /* ]] && TARGET_DIR="$(pwd)/$TARGET_DIR"
ELF="$TARGET_DIR/$TARGET/release/$BINARY_NAME"
FLASH_DIR="${FLASH_DIR:-$TARGET_DIR/bl616-flash}"; RAW_BIN="$FLASH_DIR/$BINARY_NAME.bin"
BOARD_DIR="$BL_SDK_BASE/bsp/board/$BOARD"; CONFIG_DIR="$BOARD_DIR/config"
POST_PROC="$BL_SDK_BASE/tools/bflb_tools/bflb_fw_post_proc/bflb_fw_post_proc-ubuntu"
FLASH_CFG_TOOL="$BL_SDK_BASE/tools/bflb_tools/flash_prog_cfg.py"
FLASH_TOOL="$BL_SDK_BASE/tools/bflb_tools/bouffalo_flash_cube/BLFlashCommand-ubuntu"
PARTITION_TABLE="${PARTITION_TABLE:-$CONFIG_DIR/partition_cfg_4M.toml}"
DTS="${DTS:-$CONFIG_DIR/bl_factory_params_IoTKitA_auto.dts}"
BOOT2="${BOOT2:-$(ls "$BOARD_DIR"/builtin_imgs/boot2_bl616_isp_*.bin 2>/dev/null | sort -V | tail -n1)}"
for tool in "$POST_PROC" "$FLASH_CFG_TOOL" "$FLASH_TOOL"; do [[ -f "$tool" ]] || { echo "Missing SDK tool: $tool" >&2; exit 1; }; done
for f in "$PARTITION_TABLE" "$DTS" "$BOOT2"; do [[ -f "$f" ]] || { echo "Missing: $f" >&2; exit 1; }; done
OBJCOPY=""; for c in riscv64-unknown-elf-objcopy rust-objcopy llvm-objcopy; do command -v "$c" >/dev/null 2>&1 && OBJCOPY="$c" && break; done
[[ -n "$OBJCOPY" ]] || { echo "objcopy not found" >&2; exit 1; }
cargo build --release --target "$TARGET"
mkdir -p "$FLASH_DIR"
"$OBJCOPY" -O binary -R SHAREDRAM "$ELF" "$RAW_BIN"
size=$(wc -c < "$RAW_BIN"); (( size <= 4*1024*1024 )) || { echo "Binary too large ($size). Missing -R SHAREDRAM?" >&2; exit 1; }
chmod +x "$POST_PROC" "$FLASH_TOOL"
"$POST_PROC" --chipname=bl616 --imgfile="$RAW_BIN" --brdcfgdir="$CONFIG_DIR"
python3 "$FLASH_CFG_TOOL" --chipname=bl616 --partfile="$PARTITION_TABLE" --dtsfile="$DTS" --cfgdir="$CONFIG_DIR" --boot2file="$BOOT2" --ptfile="$FLASH_DIR/partition.bin" --boot2opt=0x0 --ptopt=0x1 --dtsopt=0x1 --flashfile="$RAW_BIN" --flashopt=0x2
mv flash_prog_cfg.ini "$FLASH_DIR/flash_prog_cfg.ini"
echo "Hold BOOT, press RESET, release BOOT, then press Enter to flash..."; read -r _
"$FLASH_TOOL" --chipname=bl616 --port="$PORT" --baudrate="$BAUDRATE" --config="$FLASH_DIR/flash_prog_cfg.ini"

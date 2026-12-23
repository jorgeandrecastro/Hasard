#!/usr/bin/env bash
# Generates the PAC registers from svd/gd32vw553-sdk.svd (see tools/sdk2svd.py).
# svd2rust options vary by version: check `svd2rust --help`.
# No svdtools step: unlike BL61x, the generated SVD is complete
# (registers, fields and per-peripheral interrupts) and corrections
# live in tools/sdk2svd.py.
set -euo pipefail
cd "$(dirname "$0")"

SVD=svd/gd32vw553-sdk.svd
SETTINGS=svd2rust-settings.yaml
# Default SDK: local, non-redistributed clone (third_party/, see NOTICE).
SDK="${GD32VW55X_SDK:-third_party/GD32VW55x_Firmware_Library}"
if [ -n "${GD32VW55X_SDK:-}" ] || [ -d "$SDK" ]; then
    python3 tools/sdk2svd.py "$SDK"
elif [ ! -f "$SVD" ]; then
    echo "Missing $SVD and no SDK clone ($SDK). Clone:"
    echo "  git clone --depth 1 https://github.com/GigaDevice-GD32-MCU/GD32VW55x_Firmware_Library $SDK"
    exit 1
else
    echo "SDK absent ($SDK): reusing the existing SVD as-is."
fi
[ -f "$SVD" ] || { echo "Missing $SVD"; exit 1; }
[ -f "$SETTINGS" ] || { echo "Missing $SETTINGS"; exit 1; }
python3 tools/check_svd.py "$SVD"
python3 tools/check_memory_map.py
python3 tools/check_todos.py --svd-only "$SVD"

command -v svd2rust  >/dev/null || cargo install svd2rust  --locked
command -v form      >/dev/null || cargo install form      --locked

# 1. Generate into a temporary directory
GEN=target/gen
rm -rf "$GEN" && mkdir -p "$GEN"
( cd "$GEN" && svd2rust --target riscv --settings "../../$SETTINGS" -i "../../$SVD" )

# 2. Split into modules, without touching memory_map.rs
find src -mindepth 1 ! -name memory_map.rs -delete
form -i "$GEN/lib.rs" -o src/
[ -f "$GEN/device.x" ] && cp "$GEN/device.x" device.x || true
python3 -c 'from pathlib import Path; p = Path("device.x"); t = p.read_text().rstrip(); p.write_text(t + ("\n" if t else ""))'
grep -q "pub mod memory_map" src/lib.rs || printf '\npub mod memory_map;\n' >> src/lib.rs

cargo fmt
python3 tools/fix_self_reexports.py src
cargo fmt
python3 tools/check_todos.py "$SVD"
python3 tools/check_interrupts.py
echo "OK: now run 'cargo build'."

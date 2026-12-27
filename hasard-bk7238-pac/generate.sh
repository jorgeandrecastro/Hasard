#!/usr/bin/env bash
# Generates the PAC registers from svd/bk7238-sdk.svd (see tools/sdk2svd.py).
# svd2rust options vary by version: check `svd2rust --help`.
# Code generation uses an interrupt-stripped SVD copy (see
# tools/strip_interrupts.py): the default rendering would emit interrupt
# machinery for a different core profile. IRQ/FIQ numbers stay in the
# committed SVD + src/memory_map.rs.
set -euo pipefail
cd "$(dirname "$0")"

SVD=svd/bk7238-sdk.svd
# Default SDK: local, non-redistributed clone (third_party/, see NOTICE).
SDK="${BK7238_SDK:-third_party/beken_freertos_sdk_release}"
if [ -n "${BK7238_SDK:-}" ] || [ -d "$SDK" ]; then
    python3 tools/sdk2svd.py "$SDK"
elif [ ! -f "$SVD" ]; then
    echo "Missing $SVD and no SDK clone ($SDK). Sparse-clone:"
    echo "  git clone --depth 1 --filter=blob:none --sparse https://github.com/YanMinge/beken_freertos_sdk_release.git $SDK"
    echo "  git -C $SDK sparse-checkout set beken378/driver beken378/app/config"
    exit 1
else
    echo "SDK absent ($SDK): reusing the existing SVD as-is."
fi
[ -f "$SVD" ] || { echo "Missing $SVD"; exit 1; }
python3 tools/check_svd.py "$SVD"
python3 tools/check_memory_map.py
python3 tools/check_todos.py --svd-only "$SVD"

command -v svd2rust  >/dev/null || cargo install svd2rust --locked
command -v form      >/dev/null || cargo install form      --locked

# 1. Generate into a temporary directory (from the interrupt-stripped SVD)
GEN=target/gen
rm -rf "$GEN" && mkdir -p "$GEN"
python3 tools/strip_interrupts.py
( cd "$GEN" && svd2rust -i "bk7238-noirq.svd" )

# 2. Split into modules, without touching memory_map.rs
find src -mindepth 1 ! -name memory_map.rs -delete
form -i "$GEN/lib.rs" -o src/
grep -q "pub mod memory_map" src/lib.rs || printf '\npub mod memory_map;\n' >> src/lib.rs

cargo fmt
python3 tools/drop_interrupt_module.py
python3 tools/fix_self_reexports.py src
cargo fmt
python3 tools/check_todos.py "$SVD"
python3 tools/check_interrupts.py
echo "OK: now run 'cargo build' for a no_std target (e.g. thumbv7em-none-eabihf as a generic compile check)."

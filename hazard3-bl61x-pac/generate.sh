#!/usr/bin/env bash
# Génère les registres de la PAC depuis svd/bl616-sdk.svd (voir tools/sdk2svd.py).
# Les options de svd2rust varient selon la version : vérifie `svd2rust --help`.
set -euo pipefail
cd "$(dirname "$0")"

SVD=svd/bl616-sdk.svd
SETTINGS=svd2rust-settings.yaml
# Optionnel : régénère $SVD et patches/interrupts.yaml depuis un clone de bouffalo_sdk
if [ -n "${BOUFFALO_SDK:-}" ]; then python3 tools/sdk2svd.py "$BOUFFALO_SDK"; fi
[ -f "$SVD" ] || { echo "Manque $SVD (voir svd/README.md)"; exit 1; }
[ -f "$SETTINGS" ] || { echo "Manque $SETTINGS"; exit 1; }
python3 tools/check_svd.py "$SVD"
python3 tools/check_memory_map.py
python3 tools/check_todos.py --svd-only "$SVD"

command -v svd2rust  >/dev/null || cargo install svd2rust  --locked
command -v form      >/dev/null || cargo install form      --locked
command -v svdtools  >/dev/null || cargo install svdtools  --locked

# 1. Patch du SVD -> svd/bl616-sdk.svd.patched
svdtools patch patches/bl616.yaml

# 2. Génération dans un dossier temporaire
GEN=target/gen
rm -rf "$GEN" && mkdir -p "$GEN"
( cd "$GEN" && svd2rust --target riscv --settings "../../$SETTINGS" -i ../../svd/bl616-sdk.svd.patched )

# 3. Découpage en modules, sans toucher à memory_map.rs
find src -mindepth 1 ! -name memory_map.rs -delete
form -i "$GEN/lib.rs" -o src/
[ -f "$GEN/device.x" ] && cp "$GEN/device.x" device.x || true
python3 -c 'from pathlib import Path; p = Path("device.x"); t = p.read_text().rstrip(); p.write_text(t + ("\n" if t else ""))'
grep -q "pub mod memory_map" src/lib.rs || printf '\npub mod memory_map;\n' >> src/lib.rs

cargo fmt
python3 tools/fix_self_reexports.py src
python3 tools/gate_bl618.py src/lib.rs
cargo fmt
python3 tools/check_todos.py "$SVD"
python3 tools/check_interrupts.py
echo "OK : lance maintenant 'cargo build' (et 'cargo build --features bl618')."

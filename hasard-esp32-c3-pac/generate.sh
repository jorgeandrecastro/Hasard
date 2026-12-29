#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
SVD=svd/esp32c3.svd
SETTINGS=svd2rust-settings.yaml
[ -f "$SVD" ] || { echo "Missing $SVD"; exit 1; }
command -v svd2rust  >/dev/null || cargo install svd2rust  --locked
command -v form      >/dev/null || cargo install form      --locked
GEN=target/gen
rm -rf "$GEN" && mkdir -p "$GEN"
( cd "$GEN" && svd2rust --target riscv --settings "../../$SETTINGS" -i "../../$SVD" )
find src -mindepth 1 -delete
form -i "$GEN/lib.rs" -o src/
[ -f "$GEN/device.x" ] && cp "$GEN/device.x" device.x || true
grep -q "pub mod memory_map" src/lib.rs || true
cargo fmt
echo "OK"

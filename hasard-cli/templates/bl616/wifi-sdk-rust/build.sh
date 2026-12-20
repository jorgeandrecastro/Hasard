#!/usr/bin/env bash
set -euo pipefail
# Builds BL616 WiFi app: Bouffalo SDK FreeRTOS/lwIP + Rust staticlib (HW-validated v1).
ROOT="$(cd "$(dirname "$0")" && pwd)"
SDK="${BL_SDK_BASE:?set BL_SDK_BASE (Bouffalo SDK path)}"
SSID="${WIFI_SSID:-${ssid:-}}"
PASS="${WIFI_PASS:-${pass:-}}"
[ -n "$SSID" ] && [ -n "$PASS" ] || { echo "set WIFI_SSID and WIFI_PASS"; exit 1; }
NAME="{{project-name}}"

echo "== build rust staticlib =="
(cd "$ROOT" && cargo build --release --target riscv32imafc-unknown-none-elf --manifest-path Cargo.toml)

WORK="${WORK:-$ROOT/.work/wifi_sta_auto}"
rm -rf "$WORK"
mkdir -p "$(dirname "$WORK")"
cp -r "$SDK/examples/wifi/wifi_sta" "$WORK"
cp "$ROOT/c_main.c" "$WORK/main.c"

python3 - <<PY
p='$WORK/CMakeLists.txt'
s=open(p).read()
old='''sdk_add_include_directories(.)
sdk_set_main_file(main.c)
project(wifi_sta)'''
new='''sdk_add_include_directories(.)
sdk_set_main_file(main.c)
target_link_libraries(app $ROOT/target/riscv32imafc-unknown-none-elf/release/lib${NAME//-/_}_rust.a)
project(wifi_sta)'''
assert old in s, 'CMakeLists patch failed'
open(p,'w').write(s.replace(old,new))
print('cmake patched')
PY

cd "$WORK"
make CHIP=bl616 BOARD=bl616dk BL_SDK_BASE="$SDK" \
  EXTRA_CPPFLAGS="-DWIFI_SSID=\\\"$SSID\\\" -DWIFI_PASS=\\\"$PASS\\\"" -j4

if [ "${1:-}" = "flash" ]; then
  shift
  COMX="${COMX:-/dev/ttyUSB0}"
  for a in "$@"; do case "$a" in COMX=*) COMX="${a#COMX=}" ;; esac; done
  make CHIP=bl616 BOARD=bl616dk BL_SDK_BASE="$SDK" COMX="$COMX" flash
fi

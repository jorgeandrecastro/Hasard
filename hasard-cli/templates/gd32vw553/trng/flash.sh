#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")"

TARGET=riscv32imafc-unknown-none-elf
BIN_NAME="${BIN_NAME:-$(basename "$PWD")}"
ELF="target/$TARGET/release/$BIN_NAME"
BIN="target/$TARGET/release/$BIN_NAME.bin"

echo "Building GD32VW553 firmware..."
cargo build --release --target "$TARGET" --bin $BIN_NAME

OBJCOPY=""
for candidate in rust-objcopy llvm-objcopy riscv64-unknown-elf-objcopy; do
    if command -v "$candidate" >/dev/null 2>&1; then
        OBJCOPY="$candidate"
        break
    fi
done
if [[ -z "$OBJCOPY" ]]; then
    echo "Need rust-objcopy, llvm-objcopy or riscv64-unknown-elf-objcopy in PATH." >&2
    echo "Install with: rustup component add llvm-tools" >&2
    exit 1
fi

echo "Converting ELF to raw binary..."
"$OBJCOPY" -O binary "$ELF" "$BIN"
echo "Firmware binary: $BIN"

# Flashing needs a debug probe or the board's GDLink USB drive; the GD32VW553
# has no sketched-on UART bootloader in this template, so pick one path:
#
# 1) GDLink USB drive (START-style boards): copy the binary onto the
#    Gigadevice USB mass-storage drive exposed by the probe.
#      GD_DRIVE=/media/$USER/GD32VW553 ./flash.sh
#
# 2) OpenOCD with a GDLink/J-Link/CMSIS-DAP probe: point OPENOCD_CFG at a
#    config that selects the probe and the Nuclei N307 target, e.g.
#      openocd -f interface/gdlink.cfg -f target/nuclei_n307.cfg
#    (config names vary by OpenOCD build; adjust to your installation).
#      OPENOCD_CFG="-f interface/gdlink.cfg -f target/nuclei_n307.cfg" ./flash.sh

if [[ -n "${GD_DRIVE:-}" ]]; then
    if [[ ! -d "$GD_DRIVE" ]]; then
        echo "GD_DRIVE not found or not mounted: $GD_DRIVE" >&2
        exit 1
    fi
    echo "Copying $BIN to $GD_DRIVE/firmware.bin ..."
    cp "$BIN" "$GD_DRIVE/firmware.bin"
    echo "Done. The board should reset and run the new firmware."
    exit 0
fi

# 3) UART ISP via the ROM bootloader (CH340 boards, e.g. GD32VW553-IOT):
#    set BOOT0=1 (PC8 high), BOOT1=0 (PB1 low) on the board DIP switches,
#    press RESET, then:
#      TYUTOOL=1 ./flash.sh            # uses ${PORT:-/dev/ttyUSB0}
#    tyutool uploads a RAM loader over the mask ROM, then programs and
#    SHA-256-verifies the image. Afterwards set BOOT0=0 and press RESET.
#    https://github.com/tuya/tyutool
if [[ "${TYUTOOL:-}" == "1" ]]; then
    if ! command -v tyutool >/dev/null 2>&1; then
        echo "tyutool not found in PATH (see https://github.com/tuya/tyutool)." >&2
        exit 1
    fi
    echo "Flashing via UART ISP (tyutool, GD32VW553 ROM bootloader)..."
    echo "Board must be in ISP mode: BOOT0=1 (PC8 high), BOOT1=0 (PB1 low), then RESET."
    tyutool write -d gd32vw553 -f "$BIN" -p "${PORT:-/dev/ttyUSB0}"
    echo "Done. Set BOOT0=0 and press RESET to run the firmware."
    exit 0
fi

if [[ -n "${OPENOCD_CFG:-}" ]]; then
    if ! command -v openocd >/dev/null 2>&1; then
        echo "openocd not found in PATH." >&2
        exit 1
    fi
    echo "Flashing via OpenOCD: $OPENOCD_CFG"
    # shellcheck disable=SC2086
    openocd $OPENOCD_CFG -c "program $BIN verify reset exit"
    echo "Firmware successfully flashed."
    exit 0
fi

cat >&2 <<'EOF'

Built the firmware binary, but no flashing path was selected.

Option 1 - GDLink USB drive (START-style boards):
  GD_DRIVE=/media/$USER/<drive> ./flash.sh
  (copy target/riscv32imafc-unknown-none-elf/release/$BIN_NAME.bin
   onto the Gigadevice USB drive as firmware.bin)

Option 2 - OpenOCD with GDLink/J-Link/CMSIS-DAP probe:
  OPENOCD_CFG="-f interface/gdlink.cfg -f target/nuclei_n307.cfg" ./flash.sh
  (adjust interface/target config names to your OpenOCD installation)

Option 3 - UART ISP via CH340 (ROM bootloader, tyutool):
  set BOOT0 switch ON (PC8 high), BOOT1 switch OFF (PB1 low), press RESET
  TYUTOOL=1 ./flash.sh        # serial port: ${PORT:-/dev/ttyUSB0}
  then set BOOT0=OFF and press RESET to run the firmware

See README.md ("Flash") for details.
EOF
exit 1

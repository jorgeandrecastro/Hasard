#!/usr/bin/env bash
set -Eeuo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")"

TARGET="thumbv5te-none-eabi"
BINARY_NAME="{{project-name}}"
ELF="${CARGO_TARGET_DIR:-target}/$TARGET/release/$BINARY_NAME"
IMAGE_NAME="image_bk7238_app.0x011000.rbl"
IMAGE="$PWD/$IMAGE_NAME"

detect_port() {
    if [[ -n "${PORT:-}" ]]; then
        printf '%s\n' "$PORT"
        return
    fi
    local by_id
    by_id="$(ls /dev/serial/by-id/* 2>/dev/null | head -n1 || true)"
    if [[ -n "$by_id" ]]; then
        printf '%s\n' "$by_id"
        return
    fi
    for p in /dev/ttyUSB0 /dev/ttyACM0; do
        if [[ -e "$p" ]]; then
            printf '%s\n' "$p"
            return
        fi
    done
    printf '%s\n' "/dev/ttyUSB0"
}

MODE="${1:-flash}"
PORT_ARG="${2:-}"
if [[ "$MODE" != "flash" && "$MODE" != "build" && "$MODE" != "--help" && "$MODE" != "-h" ]]; then
    PORT_ARG="$MODE"
    MODE="flash"
fi
PORT="${PORT_ARG:-$(detect_port)}"

if [[ "${1:-}" == "--help" || "${1:-}" == "-h" ]]; then
    cat <<EOF
Usage: ./flash.sh [flash|build] [port]

  flash  Build, package and flash the firmware (default).
  build  Build and package only (./$IMAGE_NAME).

Environment:
  PORT=/dev/ttyUSB0  Serial port for flashing (auto-detected when omitted).
  CARGO_TARGET_DIR   Cargo target directory (default: target).
  LTCHIPTOOL         Path to ltchiptool (default: ltchiptool or pipx run ltchiptool).
EOF
    exit 0
fi
if [[ $# -gt 2 ]]; then
    echo "Usage: ./flash.sh [flash|build] [port]" >&2
    exit 2
fi

if ! command -v cargo >/dev/null 2>&1; then
    echo "cargo not found in PATH." >&2
    exit 1
fi

if [[ -n "${LTCHIPTOOL:-}" ]]; then
    read -r -a LTCHIPTOOL_CMD <<<"$LTCHIPTOOL"
elif command -v ltchiptool >/dev/null 2>&1; then
    LTCHIPTOOL_CMD=(ltchiptool)
elif command -v pipx >/dev/null 2>&1; then
    LTCHIPTOOL_CMD=(pipx run ltchiptool)
else
    echo "ltchiptool not found in PATH and pipx is not installed." >&2
    echo "Install it with: pipx install ltchiptool" >&2
    exit 1
fi

for tool in arm-none-eabi-gcc-nm arm-none-eabi-objcopy; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "Required tool not found in PATH: $tool" >&2
        echo "Install an ARM GNU toolchain, or symlink rustup's llvm-nm/llvm-objcopy under these names." >&2
        exit 1
    fi
done

echo "Building BK7238 firmware (nightly + build-std=core)..."
CARGO_PROFILE_RELEASE_STRIP=none cargo +nightly build \
    -Z build-std=core \
    --target "$TARGET" \
    --release \
    --bin "$BINARY_NAME"

if [[ ! -s "$ELF" ]]; then
    echo "ELF not found: $ELF" >&2
    exit 1
fi

echo "Packaging BK7238 app image with ltchiptool..."
"${LTCHIPTOOL_CMD[@]}" elf2bin xh-wb3s "$ELF" 0

ELF_DIR="$(cd -- "$(dirname -- "$ELF")" && pwd)"
GENERATED="$ELF_DIR/$IMAGE_NAME"
if [[ ! -f "$GENERATED" && -f "$PWD/$IMAGE_NAME" ]]; then
    GENERATED="$PWD/$IMAGE_NAME"
fi
if [[ ! -f "$GENERATED" ]]; then
    echo "ltchiptool did not produce $IMAGE_NAME (looked in $ELF_DIR and $PWD)." >&2
    exit 1
fi
if [[ "$GENERATED" != "$IMAGE" ]]; then
    cp -- "$GENERATED" "$IMAGE"
fi
echo "Firmware image: $IMAGE"

if [[ "$MODE" == "build" ]]; then
    echo "Build/package only. Flash with: PORT=$PORT ./flash.sh"
    exit 0
fi

echo "Flashing $IMAGE to $PORT (BK7238 download mode)..."
"${LTCHIPTOOL_CMD[@]}" flash write \
    -d "$PORT" \
    -f bk7238 \
    -s 0x11000 \
    "$IMAGE"
echo "Done. Reset the board (release CEN) to run the new firmware."

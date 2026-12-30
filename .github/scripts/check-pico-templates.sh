#!/usr/bin/env bash
set -euo pipefail

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cli="${CLI_BIN:-$repo/hasard-cli/target/release/hasard-cli}"
target="${TARGET:-riscv32imac-unknown-none-elf}"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

if [ ! -x "$cli" ]; then
    echo "CLI binary not found or not executable: $cli" >&2
    exit 1
fi

patch_local_crates() {
    local manifest="$1" name
    {
        printf '\n[patch.crates-io]\n'
        for name in \
            hasard-rp hasard-rp-pac \
            hasard-crypto hasard-crypto-rand hasard-crypto-rustcrypto \
            hasard-executor hasard-executor-macros hasard-executor-timer-queue \
            hasard-time hasard-time-driver hasard-time-queue-utils \
            hasard-sync hasard-futures hasard-hal-internal hasard-embedded-hal \
            hasard-unitrait hasard-unitrait-macros hasard-usb-driver hasard-rtos \
            hasard-cyw43 hasard-cyw43-pio hasard-net-driver-channel hasard-net hasard-net-async; do
            if [ -f "$repo/$name/Cargo.toml" ]; then
                printf '%s = { path = "%s" }\n' "$name" "$repo/$name"
            fi
        done
    } >> "$manifest"
}

projects=(
    "pico2 quirky"
    "pico2 sha256"
    "pico2 trng"
    "pico2 crypto"
    "pico2 otp-crypto"
    "pico2 rtos-hasard-smoke"
    "pico2-w quirky"
    "pico2-w quirky-pio"
)

for spec in "${projects[@]}"; do
    read -r chip example <<< "$spec"
    name="ci-${chip}-${example}"
    echo "::group::generate $name ($chip / $example)"
    (cd "$work" && "$cli" new "$name" --chip "$chip" --example "$example")
    patch_local_crates "$work/$name/Cargo.toml"
    echo "::endgroup::"
    echo "::group::cargo check $name ($chip / $example)"
    (cd "$work/$name" && env -u CARGO_BUILD_TARGET CARGO_TARGET_DIR="$work/target" cargo check --release --target "$target")
    echo "::endgroup::"
done

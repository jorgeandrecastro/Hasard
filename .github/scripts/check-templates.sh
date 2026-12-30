#!/usr/bin/env bash
set -euo pipefail

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cli="${CLI_BIN:-$repo/hasard-cli/target/release/hasard-cli}"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
target_dir="${CARGO_TARGET_DIR:-$work/target}"

if [ ! -x "$cli" ]; then
    echo "CLI binary not found or not executable: $cli" >&2
    exit 1
fi

package_name() {
    awk '
        /^\[package\]/ { in_package = 1; next }
        /^\[/ { in_package = 0 }
        in_package && /^name[[:space:]]*=/ {
            line = $0
            sub(/^name[[:space:]]*=[[:space:]]*"/, "", line)
            sub(/".*/, "", line)
            print line
            exit
        }
    ' "$1"
}

patch_local_crates() {
    local manifest="$1" dir name
    {
        printf '\n[patch.crates-io]\n'
        for dir in "$repo"/hasard-*/; do
            [ -f "$dir/Cargo.toml" ] || continue
            name="$(package_name "$dir/Cargo.toml")"
            [ -n "$name" ] || continue
            printf '%s = { path = "%s" }\n' "$name" "${dir%/}"
        done
    } >> "$manifest"
}

if [ "$#" -gt 0 ]; then
    chips=("$@")
else
    chips=()
    for dir in "$repo"/hasard-cli/templates/*/; do
        [ -d "$dir" ] || continue
        chips+=("$(basename "$dir")")
    done
fi

for chip in "${chips[@]}"; do
    chip_dir="$repo/hasard-cli/templates/$chip"
    if [ ! -d "$chip_dir" ]; then
        echo "Unknown chip: $chip" >&2
        exit 1
    fi
    case "$chip" in
        pico2|pico2-w|ch32v203c8t6) target=riscv32imac-unknown-none-elf ;;
        bl616|gd32vw553) target=riscv32imafc-unknown-none-elf ;;
        esp32-c3) target=riscv32imc-unknown-none-elf ;;
        bk7238) target=thumbv5te-none-eabi ;;
        *)
            echo "No target configured for chip: $chip" >&2
            exit 1
            ;;
    esac
    for dir in "$chip_dir"/*/; do
        [ -f "$dir/Cargo.toml.template" ] || continue
        example="$(basename "$dir")"
        cli_example="$example"
        if [ "$chip" = esp32-c3 ] && [ "$example" = pwm-led ]; then
            cli_example=pwm-led-fade
        fi
        name="ci-${chip}-${example}"
        echo "::group::generate $name ($chip / $cli_example)"
        (cd "$work" && "$cli" new "$name" --chip "$chip" --example "$cli_example")
        patch_local_crates "$work/$name/Cargo.toml"
        echo "::endgroup::"
        echo "::group::cargo check $name ($chip / $example)"
        if [ "$chip" = bk7238 ]; then
            (cd "$work/$name" && env -u CARGO_BUILD_TARGET CARGO_TARGET_DIR="$target_dir" cargo +nightly check --release -Z build-std=core --target "$target")
        else
            (cd "$work/$name" && env -u CARGO_BUILD_TARGET CARGO_TARGET_DIR="$target_dir" cargo +stable check --release --target "$target")
        fi
        echo "::endgroup::"
    done
done

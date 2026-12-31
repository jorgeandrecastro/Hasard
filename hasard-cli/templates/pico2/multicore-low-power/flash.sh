#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
cargo build --release
picotool load -u -v -x -t elf target/riscv32imac-unknown-none-elf/release/{{project-name}}

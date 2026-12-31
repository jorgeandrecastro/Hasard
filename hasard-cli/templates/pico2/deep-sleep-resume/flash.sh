#!/usr/bin/env bash
set -euo pipefail
ELF=target/riscv32imac-unknown-none-elf/debug/{{project_name}}
cargo build
probe-rs download --chip RP235x --probe 2e8a:000c:EB8A7FC56F8DC4A3 --protocol swd --speed 5000 "$ELF"
probe-rs reset --chip RP235x --probe 2e8a:000c:EB8A7FC56F8DC4A3 --protocol swd --connect-under-reset
echo "flashed. (deep-sleep wakes by reboot; use RTT/defmt for logs)"

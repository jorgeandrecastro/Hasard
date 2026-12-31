#!/usr/bin/env bash
set -euo pipefail
ELF=target/riscv32imac-unknown-none-elf/release/{{project_name}}
RISCV_RT_BASE_ISA=rv32i RISCV_RT_LLVM_ARCH_PATCH=1 cargo build --release
echo "Flash: picotool load -x $ELF (or uf2 convert)"

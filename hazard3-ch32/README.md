# hazard3-ch32

RISC-V HAL for WCH CH32 microcontrollers.

The initial implementation targets the CH32V203 family and its QingKe V4B
core. It deliberately does not depend on a separate peripheral access crate:
register definitions and chip-specific implementations are developed directly
in this crate.

```toml
[dependencies]
hazard3-ch32 = { version = "0.1", features = ["ch32v203", "critical-section-impl"] }
```

Build for QingKe V4B:

```sh
rustup target add riscv32imac-unknown-none-elf
cargo build --release \
  --target riscv32imac-unknown-none-elf \
  --features ch32v203,rt,critical-section-impl
```

Hardware support is provided only after validation on a physical CH32V203
board. The family feature does not imply that every exact package or board
has been tested.

The `unsafe-trust-wch-atomics` feature is deliberately opt-in. WCH QingKe
V4 atomics must be validated on the target board before enabling it.

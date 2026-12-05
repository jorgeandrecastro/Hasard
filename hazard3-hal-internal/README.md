# hazard3-hal-internal

> **Published replacement:** `hazard3-hal-internal` replaces the formerly published `embassy-hal-internal-riscv`.
> See the project repository for the publication status of the Hazard3 packages.
> Upstream license and attribution notices are retained.

[![Crates.io](https://img.shields.io/crates/v/hazard3-hal-internal.svg)](https://crates.io/crates/hazard3-hal-internal)
[![docs.rs](https://docs.rs/hazard3-hal-internal/badge.svg)](https://docs.rs/hazard3-hal-internal)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20or%20Apache--2.0-blue.svg)](https://opensource.org/licenses/MIT)

> **Unofficial, RISC-V-first fork.** This crate is part of Hazard3, an independent
> fork of selected [Embassy](https://github.com/embassy-rs/embassy) crates, maintained by
> [Jorge Andre Castro](https://github.com/jorgeandrecastro) at <https://github.com/jorgeandrecastro/Hazard3>.
> It focuses on RISC-V support, including RP2350 Hazard3 cores. Credit for the original
> work belongs to Embassy and its contributors; the MIT OR Apache-2.0 terms and original
> copyright notices are retained. Hazard3 is not affiliated with or endorsed by Embassy.

Internal implementation details for Hazard3 HALs. Do not use this crate directly;
use the relevant public Hazard3 HAL, which reexports the supported internals.

## Migration to 0.4

The Rust library is now `hazard3_hal_internal` instead of `embassy_hal_internal`. Update imports and macro paths; this is a source-breaking change. Add the package directly without a `package` alias:

```toml
[dependencies]
hazard3-hal-internal = "0.4.0"
```

Use compatible versions of the other Hazard3 crates together; older releases may use different library names.

## RISC-V support

This fork adds a `riscv` feature providing interrupt handling for the RP2350 Hazard3 RISC-V cores (`Xh3irq` extension), as a
counterpart of the Cortex-M NVIC code (`cortex-m` feature).

* `cortex-m` and `riscv` are **mutually exclusive** (enabling both is a compile error).
* The `interrupt` module offers the same kind of API on both architectures: `irq_enable`, `irq_disable`, `irq_is_enabled`,
  `irq_is_pending`, `irq_pend`, `irq_unpend`, `irq_get_priority`, `irq_set_priority` and `irq_next`.
* On RISC-V all external interrupts use the machine external interrupt. They are managed through the custom CSRs
  `meiea` (enable), `meipa` (pending), `meifa` (force), `meipra` (priority) and `meinext` (next pending IRQ).
* The `interrupt_mod!` macro (used by the HAL) generates weak default handlers, a dispatch table and the `MachineExternal`
  symbol. It is only generated when the HAL crate enables its `riscv` feature.

Use it through a HAL such as [`hazard3-rp`](https://crates.io/crates/hazard3-rp) rather than directly. The crate is imported as
`hazard3_hal_internal` and its package is `hazard3-hal-internal`.

To build and flash firmware for the RP2350 RISC-V cores, see [`rp2350-riscv-linker`](https://crates.io/crates/rp2350-riscv-linker)
(version 0.2 or later): zero-config `memory.x`, RP2350 RISC-V image definition, `.cargo/config.toml` and flashing instructions.

## Credits and license

This is Hazard3's unofficial, independent RISC-V-first fork of
[`embassy-hal-internal`](https://github.com/embassy-rs/embassy/tree/main/embassy-hal-internal).
Credit for the original work belongs to Embassy and its contributors. The original
MIT OR Apache-2.0 license terms and copyright notices are retained. Hazard3 is not
affiliated with or endorsed by Embassy.

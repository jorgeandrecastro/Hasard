# hasard-hal-internal

> **Published replacement:** `hasard-hal-internal` replaces the formerly published `embassy-hal-internal-riscv`.
> See the project repository for the publication status of the Hasard packages.
> Upstream license and attribution notices are retained.

[![Crates.io](https://img.shields.io/crates/v/hasard-hal-internal.svg)](https://crates.io/crates/hasard-hal-internal)
[![docs.rs](https://docs.rs/hasard-hal-internal/badge.svg)](https://docs.rs/hasard-hal-internal)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20or%20Apache--2.0-blue.svg)](https://opensource.org/licenses/MIT)

> **Unofficial, RISC-V-first fork.** This crate is part of Hasard, an independent
> fork of selected [Embassy](https://github.com/embassy-rs/embassy) crates, maintained by
> [Jorge Andre Castro](https://github.com/jorgeandrecastro) at <https://github.com/jorgeandrecastro/Hasard>.
> It focuses on RISC-V support, including RP2350 Hazard3 cores. Credit for the original
> work belongs to Embassy and its contributors; the MIT OR Apache-2.0 terms and original
> copyright notices are retained. Hasard is not affiliated with or endorsed by Embassy.

Internal implementation details for Hasard HALs. Do not use this crate directly;
use the relevant public Hasard HAL, which reexports the supported internals.

## Migration to 0.4

The Rust library is now `hasard_hal_internal` instead of `embassy_hal_internal`. Update imports and macro paths; this is a source-breaking change. Add the package directly without a `package` alias:

```toml
[dependencies]
hasard-hal-internal = "0.5.0"
```

Use compatible versions of the other Hasard crates together; older releases may use different library names.

## RISC-V support

The `interrupt` module unconditionally provides interrupt handling for the RP2350 Hazard3 RISC-V cores
using the `Xh3irq` extension. Architecture selection and interrupt priority-bit features are no longer available.

* The `interrupt` module offers `irq_enable`, `irq_disable`, `irq_is_enabled`,
  `irq_is_pending`, `irq_pend`, `irq_unpend`, `irq_get_priority`, `irq_set_priority` and `irq_next`.
* On RISC-V all external interrupts use the machine external interrupt. They are managed through the custom CSRs
  `meiea` (enable), `meipa` (pending), `meifa` (force), `meipra` (priority) and `meinext` (next pending IRQ).
* The `interrupt_mod!` macro (used by the HAL) generates a dispatch table and the `MachineExternal`
  symbol. Default handlers are resolved at link time using `PROVIDE`. The calling crate must depend on `critical-section`.

Use it through a HAL such as [`hasard-rp`](https://crates.io/crates/hasard-rp) rather than directly. The crate is imported as
`hasard_hal_internal` and its package is `hasard-hal-internal`.

To build and flash firmware for the RP2350 RISC-V cores, see [`rp2350-riscv-linker`](https://crates.io/crates/rp2350-riscv-linker)
(version 0.2 or later): zero-config `memory.x`, RP2350 RISC-V image definition, `.cargo/config.toml` and flashing instructions.

## Credits and license

This is Hasard's unofficial, independent RISC-V-first fork of
[`embassy-hal-internal`](https://github.com/embassy-rs/embassy/tree/main/embassy-hal-internal).
Credit for the original work belongs to Embassy and its contributors. The original
MIT OR Apache-2.0 license terms and copyright notices are retained. Hasard is not
affiliated with or endorsed by Embassy.

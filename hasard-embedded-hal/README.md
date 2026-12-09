# hasard-embedded-hal

Build metadata targets `riscv32imac-unknown-none-elf`.

> **Published replacement:** `hasard-embedded-hal` replaces the formerly published `embassy-embedded-hal-riscv`.
> See the project repository for the publication status of the Hasard packages.
> Upstream license and attribution notices are retained.

[![Crates.io](https://img.shields.io/crates/v/hasard-embedded-hal.svg)](https://crates.io/crates/hasard-embedded-hal)
[![docs.rs](https://docs.rs/hasard-embedded-hal/badge.svg)](https://docs.rs/hasard-embedded-hal)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20or%20Apache--2.0-blue.svg)](https://opensource.org/licenses/MIT)

> **Unofficial, RISC-V-first fork.** `hasard-embedded-hal` is an independent fork of [`embassy-embedded-hal`](https://github.com/embassy-rs/embassy/tree/main/embassy-embedded-hal)
> taken from the Embassy `main` branch, maintained by [Jorge Andre Castro](https://github.com/jorgeandrecastro) at
> <https://github.com/jorgeandrecastro/Hasard>. It was originally republished under another name because [`hasard-rp`](https://crates.io/crates/hasard-rp)
> needs the unreleased changes of `main`, and crates.io does not accept git dependencies.
> Add `hasard-embedded-hal` directly in Cargo.toml and import it as `hasard_embedded_hal`.
> **Use the `hasard-*` versions of the forked crates together** (`hasard-time`, `hasard-executor`, `hasard-sync`, ...) to avoid duplicate/incompatible copies in your build.

Collection of utilities to use `embedded-hal` and `embedded-storage` traits with Embassy.

- Shared SPI and I2C buses, both blocking and async, with a `SetConfig` trait allowing changing bus configuration (e.g. frequency) between devices on the same bus.
- Async utilities
    - Adapters to convert from blocking to (fake) async.
    - Adapters to insert yields on trait operations.
- Flash utilities
    - Split a flash memory into smaller partitions.
    - Concatenate flash memories together.
    - Simulated in-memory flash.

## Migration to 0.3.0

The Rust library is now `hasard_embedded_hal` instead of `embassy_embedded_hal`. Update imports and macro paths; this is a source-breaking change. Add the package directly without a `package` alias:

```toml
[dependencies]
hasard-embedded-hal = "0.5"
```

Use compatible versions of the other Hasard crates together; older releases may use different library names.
The async adapters now use `hasard-futures` rather than `embassy-futures`.
Version 0.5 updates the optional `hasard-time` dependency to 0.5, a breaking dependency change.

## Acknowledgements

This crate is part of Hasard, an unofficial, independent RISC-V-first fork of the
[Embassy project](https://github.com/embassy-rs/embassy). Credit for the original work remains
with Embassy and its contributors. The original MIT OR Apache-2.0 terms and copyright notices
are retained (see `LICENSE-MIT` and `LICENSE-APACHE`). Hasard is not affiliated with or
endorsed by Embassy.
Thank you to the Embassy team and contributors for their work.

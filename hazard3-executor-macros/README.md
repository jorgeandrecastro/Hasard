# hazard3-executor-macros

> **Published replacement:** `hazard3-executor-macros` replaces the formerly published `embassy-executor-macros-riscv`.
> See the project repository for the publication status of the Hazard3 packages.
> Upstream license and attribution notices are retained.

[![Crates.io](https://img.shields.io/crates/v/hazard3-executor-macros.svg)](https://crates.io/crates/hazard3-executor-macros)
[![docs.rs](https://docs.rs/hazard3-executor-macros/badge.svg)](https://docs.rs/hazard3-executor-macros)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20or%20Apache--2.0-blue.svg)](https://opensource.org/licenses/MIT)

> **Unofficial, RISC-V-first fork.** `hazard3-executor-macros` is an independent fork of [`embassy-executor-macros`](https://github.com/embassy-rs/embassy/tree/main/embassy-executor-macros)
> taken from the Embassy `main` branch, maintained by [Jorge Andre Castro](https://github.com/jorgeandrecastro) at
> <https://github.com/jorgeandrecastro/Hazard3>. It was originally republished under another name because [`hazard3-rp`](https://crates.io/crates/hazard3-rp)
> needs the unreleased changes of `main`, and crates.io does not accept git dependencies.
> Add `hazard3-executor-macros` directly in Cargo.toml and import it as `hazard3_executor_macros`.
> **Use the `hazard3-*` versions of the forked crates together** (`hazard3-time`, `hazard3-executor`, `hazard3-sync`, ...) to avoid duplicate/incompatible copies in your build.

NOTE: Do not use this crate directly. The macros are re-exported by `hazard3-executor`.

## Migration to 0.3

The Rust library is now `hazard3_executor_macros` instead of `embassy_executor_macros`. Update imports and macro paths; this is a source-breaking change. Add the package directly without a `package` alias:

```toml
[dependencies]
hazard3-executor-macros = "0.3"
```

Use compatible versions of the other Hazard3 crates together; older releases may use different library names.

## Acknowledgements

This crate is part of Hazard3, an unofficial, independent RISC-V-first fork of the
[Embassy project](https://github.com/embassy-rs/embassy). Credit for the original work remains
with Embassy and its contributors. The original MIT OR Apache-2.0 terms and copyright notices
are retained (see `LICENSE-MIT` and `LICENSE-APACHE`). Hazard3 is not affiliated with or
endorsed by Embassy.
Thank you to the Embassy team and contributors for their work.

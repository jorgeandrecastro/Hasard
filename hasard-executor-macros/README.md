# hasard-executor-macros

> **Published replacement:** `hasard-executor-macros` replaces the formerly published `embassy-executor-macros-riscv`.
> See the project repository for the publication status of the Hasard packages.
> Upstream license and attribution notices are retained.

[![Crates.io](https://img.shields.io/crates/v/hasard-executor-macros.svg)](https://crates.io/crates/hasard-executor-macros)
[![docs.rs](https://docs.rs/hasard-executor-macros/badge.svg)](https://docs.rs/hasard-executor-macros)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20or%20Apache--2.0-blue.svg)](https://opensource.org/licenses/MIT)

> **Unofficial, RISC-V-first fork.** `hasard-executor-macros` is an independent fork of [`embassy-executor-macros`](https://github.com/embassy-rs/embassy/tree/main/embassy-executor-macros)
> taken from the Embassy `main` branch, maintained by [Jorge Andre Castro](https://github.com/jorgeandrecastro) at
> <https://github.com/jorgeandrecastro/Hasard>. It was originally republished under another name because [`hasard-rp`](https://crates.io/crates/hasard-rp)
> needs the unreleased changes of `main`, and crates.io does not accept git dependencies.
> Add `hasard-executor-macros` directly in Cargo.toml and import it as `hasard_executor_macros`.
> **Use the `hasard-*` versions of the forked crates together** (`hasard-time`, `hasard-executor`, `hasard-sync`, ...) to avoid duplicate/incompatible copies in your build.

NOTE: Do not use this crate directly. The macros are re-exported by `hasard-executor`.

## Migration to 0.3

The Rust library is now `hasard_executor_macros` instead of `embassy_executor_macros`. Update imports and macro paths; this is a source-breaking change. Add the package directly without a `package` alias:

```toml
[dependencies]
hasard-executor-macros = "0.3"
```

Use compatible versions of the other Hasard crates together; older releases may use different library names.

## Acknowledgements

This crate is part of Hasard, an unofficial, independent RISC-V-first fork of the
[Embassy project](https://github.com/embassy-rs/embassy). Credit for the original work remains
with Embassy and its contributors. The original MIT OR Apache-2.0 terms and copyright notices
are retained (see `LICENSE-MIT` and `LICENSE-APACHE`). Hasard is not affiliated with or
endorsed by Embassy.
Thank you to the Embassy team and contributors for their work.

# hasard-unitrait-macros

> **Published replacement:** `hasard-unitrait-macros` replaces the formerly published `unitrait-macros-riscv`.
> See the project repository for the publication status of the Hasard packages.
> Upstream license and attribution notices are retained.

[![Crates.io](https://img.shields.io/crates/v/hasard-unitrait-macros.svg)](https://crates.io/crates/hasard-unitrait-macros)
[![docs.rs](https://docs.rs/hasard-unitrait-macros/badge.svg)](https://docs.rs/hasard-unitrait-macros)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20or%20Apache--2.0-blue.svg)](https://opensource.org/licenses/MIT)

> **Unofficial, RISC-V-first fork.** `hasard-unitrait-macros` is an independent fork of `unitrait-macros` (unreleased 2.0.0 revision `bb96601` of [embassy-rs/unitrait](https://github.com/embassy-rs/unitrait)),
> maintained by [Jorge Andre Castro](https://github.com/jorgeandrecastro) at <https://github.com/jorgeandrecastro/Hasard>.
> It was originally republished under another name because [`hasard-rp`](https://crates.io/crates/hasard-rp) needs these unreleased changes and crates.io does not accept git dependencies.
> Add `hasard-unitrait-macros` directly in Cargo.toml and import it as `hasard_unitrait_macros`.
> Use the related Hasard crates together to avoid duplicate/incompatible copies in your build.

Implementation detail of the `unitrait` crate

## Migration to 0.3.0

The Rust library is now `hasard_unitrait_macros` instead of `unitrait_macros`. Update imports and macro paths; this is a source-breaking change. Add the package directly without a `package` alias:

```toml
[dependencies]
hasard-unitrait-macros = "0.3"
```

Use compatible versions of the other Hasard crates together; older releases may use different library names.

## Acknowledgements

This crate is part of Hasard, an unofficial, independent RISC-V-first fork of the
[Embassy project](https://github.com/embassy-rs/embassy). Credit for the original work remains
with Embassy and its contributors. The original MIT OR Apache-2.0 terms and copyright notices
are retained (see `LICENSE-MIT` and `LICENSE-APACHE`). Hasard is not affiliated with or
endorsed by Embassy.
Thank you to the Embassy team and contributors for their work.

# hasard-time-queue-utils

Build metadata targets `riscv32imc-unknown-none-elf`.

> **Published replacement:** `hasard-time-queue-utils` replaces the former RISC-V timer queue package.
> See the project repository for the publication status of the Hasard packages.
> Upstream license and attribution notices are retained.

[![Crates.io](https://img.shields.io/crates/v/hasard-time-queue-utils.svg)](https://crates.io/crates/hasard-time-queue-utils)
[![docs.rs](https://docs.rs/hasard-time-queue-utils/badge.svg)](https://docs.rs/hasard-time-queue-utils)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20or%20Apache--2.0-blue.svg)](https://opensource.org/licenses/MIT)

> **Unofficial, RISC-V-first fork.** `hasard-time-queue-utils` provides Hasard's timer queue utilities,
> maintained by [Jorge Andre Castro](https://github.com/jorgeandrecastro) at <https://github.com/jorgeandrecastro/Hasard>.
> It was originally republished under another name because [`hasard-rp`](https://crates.io/crates/hasard-rp) needs these unreleased changes and crates.io does not accept git dependencies.
> Add `hasard-time-queue-utils` directly in Cargo.toml and import it as `hasard_time_queue_utils`.
> Use the related Hasard crates together to avoid duplicate/incompatible copies in your build.

This crate contains timer queues to help implement a [`hasard-time-driver`](https://crates.io/crates/hasard-time-driver).

As a HAL user, you should not need to depend on this crate.

As a HAL implementer, you need to depend on this crate if you want to implement a time driver,
but how you should do so is documented in `hasard-time-driver`.

## Migration to 0.3.0

The Rust library is now `hasard_time_queue_utils` instead of `embassy_time_queue_utils`. Update imports and macro paths; this is a source-breaking change. Add the package directly without a `package` alias:

```toml
[dependencies]
hasard-time-queue-utils = "0.3"
```

Use compatible versions of the other Hasard crates together; older releases may use different library names.
The Cargo `links` key is now `hasard-time-queue`, and the build metadata keys
use `hasard` instead of `embassy`. The historical ABI symbols remain unchanged.

## Acknowledgements

This crate is part of Hasard, an unofficial, independent RISC-V-first fork of the
[Embassy project](https://github.com/embassy-rs/embassy). Credit for the original work remains
with Embassy and its contributors. The original MIT OR Apache-2.0 terms and copyright notices
are retained (see `LICENSE-MIT` and `LICENSE-APACHE`). Hasard is not affiliated with or
endorsed by Embassy.
Thank you to the Embassy team and contributors for their work.

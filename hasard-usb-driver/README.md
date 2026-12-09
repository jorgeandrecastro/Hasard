# hasard-usb-driver

Build metadata targets `riscv32imac-unknown-none-elf`.

> **Published replacement:** `hasard-usb-driver` replaces the formerly published `embassy-usb-driver-riscv`.
> See the project repository for the publication status of the Hasard packages.
> Upstream license and attribution notices are retained.

[![Crates.io](https://img.shields.io/crates/v/hasard-usb-driver.svg)](https://crates.io/crates/hasard-usb-driver)
[![docs.rs](https://docs.rs/hasard-usb-driver/badge.svg)](https://docs.rs/hasard-usb-driver)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20or%20Apache--2.0-blue.svg)](https://opensource.org/licenses/MIT)

> **Unofficial, RISC-V-first fork.** `hasard-usb-driver` is an independent fork of [`embassy-usb-driver`](https://github.com/embassy-rs/embassy/tree/main/embassy-usb-driver)
> taken from the Embassy `main` branch, maintained by [Jorge Andre Castro](https://github.com/jorgeandrecastro) at
> <https://github.com/jorgeandrecastro/Hasard>. It was originally republished under another name because [`hasard-rp`](https://crates.io/crates/hasard-rp)
> needs the unreleased changes of `main`, and crates.io does not accept git dependencies.
> Add `hasard-usb-driver` directly in Cargo.toml and import it as `hasard_usb_driver`.
> **Use the `hasard-*` versions of the forked crates together** (`hasard-time`, `hasard-executor`, `hasard-sync`, ...) to avoid duplicate/incompatible copies in your build.

This crate contains the driver traits for [`embassy-usb`]. HAL/BSP crates can implement these
traits to add support for using `embassy-usb` for a given chip/platform.

The traits are kept in a separate crate so that breaking changes in the higher-level [`embassy-usb`]
APIs don't cause a semver-major bump of this crate. This allows existing HALs/BSPs to be used
with the newer `embassy-usb` without needing updates.

If you're writing an application using USB, you should depend on the main [`embassy-usb`] crate
instead of this one.

[`embassy-usb`]: https://crates.io/crates/embassy-usb

## Migration to 0.3.0

The Rust library is now `hasard_usb_driver` instead of `embassy_usb_driver`. Update imports and macro paths; this is a source-breaking change. Add the package directly without a `package` alias:

```toml
[dependencies]
hasard-usb-driver = "0.3"
```

Use compatible versions of the other Hasard crates together; older releases may use different library names.

## Interoperability

This crate can run on any executor.

## Acknowledgements

This crate is part of Hasard, an unofficial, independent RISC-V-first fork of the
[Embassy project](https://github.com/embassy-rs/embassy). Credit for the original work remains
with Embassy and its contributors. The original MIT OR Apache-2.0 terms and copyright notices
are retained (see `LICENSE-MIT` and `LICENSE-APACHE`). Hasard is not affiliated with or
endorsed by Embassy.
Thank you to the Embassy team and contributors for their work.

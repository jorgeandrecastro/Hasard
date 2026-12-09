# hasard-net-driver

> **Migration in progress:** `hasard-net-driver` replaces the formerly published `xarxa-driver-riscv`.
> See the project repository for the publication status of the Hasard packages.
> Upstream license and attribution notices are retained.

[![docs.rs](https://docs.rs/hasard-net-driver/badge.svg)](https://docs.rs/hasard-net-driver)
[![crates.io](https://img.shields.io/crates/v/hasard-net-driver.svg)](https://crates.io/crates/hasard-net-driver)

> **RISC-V Embassy fork.** `hasard-net-driver` is a fork of upstream
> [`xarxa-driver`](https://github.com/embassy-rs/xarxa/tree/main/xarxa-driver) at commit
> `8f6f33b131deb9ff3290e0e01079537e1ed7b2ad`, republished for use by
> [`Hasard`](https://github.com/jorgeandrecastro/Hasard).
> Add `hasard-net-driver` directly in Cargo.toml and import it as `hasard_net_driver`.

The driver interface of the [`xarxa`](https://crates.io/crates/xarxa) network
stack.

Driver implementations should depend on `hasard-net-driver` instead of the full `hasard-net` crate.

## Migration to 0.3.0

The Rust library is now `hasard_net_driver` instead of `xarxa_driver`. Update imports and macro paths; this is a source-breaking change. Add the package directly without a `package` alias:

```toml
[dependencies]
hasard-net-driver = "0.3.2"
```

Use compatible new versions of the other Hasard crates together; older published versions may use different library names.

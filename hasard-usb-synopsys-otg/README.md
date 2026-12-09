# Hasard USB driver for the Synopsys USB OTG core

Build metadata targets `riscv32imac-unknown-none-elf`.

This crate implements [`hasard-usb-driver`](https://crates.io/crates/hasard-usb-driver) for Synopsys USB OTG devices. Its Rust crate name is `hasard_usb_synopsys_otg`.

It contains the "core" of the driver that is common across all chips using
the Synopsys OTG IP, but it doesn't contain chip-specific initialization such
as clock setup and GPIO muxing. You most likely don't want to use this crate
directly, but use it through a HAL that does the initialization for you.

The driver contains the core shared across chips using the Synopsys OTG IP, but does not include chip-specific initialization such as clock setup and GPIO muxing. A HAL integrating it must provide that initialization.

Use it with `hasard-usb-driver`, `hasard-sync`, and, for timed remote-wakeup or host support, `hasard-time` 0.5.
Updating the optional `hasard-time` dependency to 0.5 is a breaking change in version 0.3.

When integrating this driver directly into a compatible HAL, use:

```toml
hasard-usb-synopsys-otg = "0.3"
```

## Credits and license

This is Hasard's unofficial, independent RISC-V-first fork of
[Embassy's `embassy-usb-synopsys-otg`](https://github.com/embassy-rs/embassy/tree/main/embassy-usb-synopsys-otg).
Credit for the original work belongs to Embassy and its contributors. The original MIT OR
Apache-2.0 license terms and copyright notices are retained. Hasard is not affiliated with or
endorsed by Embassy.
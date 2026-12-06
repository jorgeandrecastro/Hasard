# Hazard3 USB driver for the Synopsys USB OTG core

Build metadata targets `riscv32imac-unknown-none-elf`.

This crate implements [`hazard3-usb-driver`](https://crates.io/crates/hazard3-usb-driver) for Synopsys USB OTG devices. Its Rust crate name is `hazard3_usb_synopsys_otg`.

It contains the "core" of the driver that is common across all chips using
the Synopsys OTG IP, but it doesn't contain chip-specific initialization such
as clock setup and GPIO muxing. You most likely don't want to use this crate
directly, but use it through a HAL that does the initialization for you.

The driver contains the core shared across chips using the Synopsys OTG IP, but does not include chip-specific initialization such as clock setup and GPIO muxing. A HAL integrating it must provide that initialization.

Use it with `hazard3-usb-driver`, `hazard3-sync`, and, for timed remote-wakeup or host support, `hazard3-time` 0.5.
Updating the optional `hazard3-time` dependency to 0.5 is a breaking change in version 0.3.

When integrating this driver directly into a compatible HAL, use:

```toml
hazard3-usb-synopsys-otg = "0.3"
```

## Credits and license

This is Hazard3's unofficial, independent RISC-V-first fork of
[Embassy's `embassy-usb-synopsys-otg`](https://github.com/embassy-rs/embassy/tree/main/embassy-usb-synopsys-otg).
Credit for the original work belongs to Embassy and its contributors. The original MIT OR
Apache-2.0 license terms and copyright notices are retained. Hazard3 is not affiliated with or
endorsed by Embassy.
# hazard3-usb

Build metadata targets `riscv32imac-unknown-none-elf` and `riscv32imc-unknown-none-elf`.

Async USB device and host stack for embedded devices in Rust.

Version 0.3 updates the optional `hazard3-time` and `hazard3-net-driver-channel`
dependencies to 0.5, breaking dependency changes.

## Features

- Native async.
- Fully lock-free: endpoints are separate objects that can be used independently without needing a central mutex. If the driver supports it, they can even be used from different priority levels.
- Suspend/resume, remote wakeup.
- USB composite devices.
- Ergonomic descriptor builder.
- Ready-to-use implementations for common USB classes (note you can still implement any class yourself outside the crate). See [Class features](#class-features) for the full list and role support.
    - Serial ports (CDC ACM)
    - Ethernet (CDC NCM)
    - Human Interface Devices (HID)
    - MIDI
    - Generic USB Display (GUD)
    - Mass Storage (MSC)
    - Test & Measurement (USBTMC)

The [`host`](https://docs.rs/hazard3-usb/latest/hazard3_usb/host/index.html) module provides USB host enumeration,
descriptor parsing, and class drivers for devices including HID, CDC ACM, mass storage, MIDI, and USB Audio Class.

## Class features

Every class driver is behind its own Cargo feature, and each submodule is gated by the
role it belongs to:

- `device` — the device stack (`UsbDevice`, `Builder`, `Handler`, and class `device` modules).
- `host` — the host stack (`host` and class `host` modules).
- `class-all` — every class driver listed below. It is enabled by default.
- `class-<name>` — one class driver, for example `class-cdc-acm` or `class-hid`.
- `embedded-io` — the `embedded-io-async` trait implementations and the `ClassError`
  mapping. Enabled by `class-cdc-acm` and `class-vcp`.
- `test-utils` — mock host allocator, loopback pipes, and golden descriptors for downstream
  class tests. Implies `host`.

| Feature | Device | Host |
|---------|--------|------|
| `class-bth` | yes | no |
| `class-ccid` | yes | yes |
| `class-cdc-acm` | yes | yes |
| `class-cdc-ncm` | yes | no |
| `class-cmsis-dap-v2` | yes | no |
| `class-dfu` | yes | no |
| `class-gip` | no | yes |
| `class-gud` | yes | no |
| `class-hid` | yes | yes |
| `class-hub` | no | yes |
| `class-midi` | yes | yes |
| `class-msc` | yes | yes |
| `class-uac` | yes | yes |
| `class-usbtmc` | yes | no |
| `class-uvc` | yes | no |
| `class-vcp` | no | yes |
| `class-web-usb` | yes | no |

`class-vcp` also enables `class-cdc-acm`, because the CP210x driver reuses the CDC ACM line
coding types.

The default features are `device`, `host`, and `class-all`, so existing users keep the full
class set. For a minimal build, disable default features and select only what you need:

```toml
[dependencies]
hazard3-usb = { version = "0.3", default-features = false, features = ["device", "class-cdc-acm"] }
```

A class that can be built for both roles needs at least one of `device` or `host`; enabling
it without either is a compile error. Device-only and host-only class features enable their
role automatically.

Device classes that own interfaces can register with `Builder::interface_handler` instead of
`Builder::handler`. Interface- and endpoint-recipient control requests are then delivered only
to the owning handler. CDC ACM, HID, and MSC already use this path.

## Adding support for new hardware

To add `hazard3-usb` support for new hardware (i.e. a new MCU chip), you have to write a driver that implements
the [`hazard3-usb-driver`](https://crates.io/crates/hazard3-usb-driver) traits.

Before writing a new driver, you can first verify whether the chip uses a common USB IP. Several widely used USB IPs already have implementations available, such as:

- **Synopsys OTG (dwc2)**: Available at [hazard3-usb-synopsys-otg](https://crates.io/crates/hazard3-usb-synopsys-otg). This IP is used by vendors like STMicroelectronics, Espressif, and others.
- **Musbmhdrc (musb)**: Available at [musb](https://crates.io/crates/musb). This IP is used by vendors like TI, MediaTek, Puya, and others.

Driver crates should depend only on `hazard3-usb-driver`, not on the main `hazard3-usb` crate.
This allows existing drivers to continue working for newer `hazard3-usb` major versions, without needing an update, if the driver
trait has not had breaking changes.

## Configuration

`hazard3-usb` has some configuration settings that are set at compile time, affecting sizes
and counts of buffers.

They can be set in two ways:

- Via Cargo features: enable a feature like `<name>-<value>`. `name` must be in lowercase and
  use dashes instead of underscores. For example. `max-interface-count-3`. Only a selection of values
  is available, check `Cargo.toml` for the list.
- Via environment variables at build time: set the variable named `HAZARD3_USB_<value>`. For example
  `HAZARD3_USB_MAX_INTERFACE_COUNT=3 cargo build`. You can also set them in the `[env]` section of `.cargo/config.toml`.
  Any value can be set, unlike with Cargo features.

Environment variables take precedence over Cargo features. If two Cargo features are enabled for the same setting
with different values, compilation fails.

### `MAX_INTERFACE_COUNT`

Max amount of interfaces that can be created in one device. Default: 4.

## Interoperability

This crate can run on any executor.

## Attribution

## Credits and license

This is Hazard3's unofficial, independent RISC-V-first fork of
[Embassy's `embassy-usb`](https://github.com/embassy-rs/embassy/tree/main/embassy-usb).
Credit for the original work belongs to Embassy and its contributors. The original MIT OR
Apache-2.0 license terms and copyright notices are retained. Hazard3 is not affiliated with or
endorsed by Embassy.

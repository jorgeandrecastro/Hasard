# hazard3-usb-dfu

Build metadata targets `riscv32imac-unknown-none-elf`.

Hazard3-compatible implementation of the USB DFU 1.1 protocol using `hazard3-boot`. It has 2 components depending on which feature is enabled by the user.

This crate is the Hazard3-namespaced fork of
[Embassy's `embassy-usb-dfu`](https://github.com/embassy-rs/embassy/tree/main/embassy-usb-dfu).
Use it together with the Hazard3 ecosystem crates and the compatible `hazard3-usb` stack.

Add the crate to your `Cargo.toml`, enabling the mode you need:

```toml
hazard3-usb-dfu = { version = "0.3", features = ["dfu"] }
```

Use the `application` feature instead for DFU runtime mode.
Version 0.3 uses `hazard3-boot` and `hazard3-usb` 0.3.

* DFU protocol mode, enabled by the `dfu` feature. This mode corresponds to the transfer phase DFU protocol described by the USB IF. It supports DFU_DNLOAD requests if marked by the user, and will automatically reset the chip once a DFU transaction has been completed. It also responds to DFU_GETSTATUS, DFU_GETSTATE, DFU_ABORT, and DFU_CLRSTATUS with no user intervention.
* DFU runtime mode, enabled by the `application feature`. This mode allows users to expose a DFU interface on their USB device, informing the host of the capability to DFU over USB, and allowing the host to reset the device into its bootloader to complete a DFU operation. Supports DFU_GETSTATUS and DFU_DETACH. When detach/reset is seen by the device as described by the standard, will write a new DFU magic number into the bootloader state in flash, and reset the system.

## Verification

`hazard3-boot` provides functionality to verify that an update binary has been correctly signed using ed25519 as described in the [Embassy bootloader documentation](https://embassy.dev/book/#_verification). Even though the linked procedure describes the signature being concatenated to the end of the update binary, `hazard3-boot` does not force this and is flexible in terms of how the signature for a binary is distributed. The current implementation in `hazard3-usb-dfu` does, however, assume that the signature is 64 bytes long and concatenated to the end of the update binary since this is the simplest way to make it work with the USB DFU mechanism. In other words, `hazard3-usb-dfu` does not currently offer the same flexibility as `hazard3-boot`.

To enable verification, you need to enable the `verify` feature.

## Credits and license

This is Hazard3's unofficial, independent RISC-V-first fork of
[Embassy's `embassy-usb-dfu`](https://github.com/embassy-rs/embassy/tree/main/embassy-usb-dfu).
Credit for the original work belongs to Embassy and its contributors. The original MIT OR
Apache-2.0 license terms and copyright notices are retained. Hazard3 is not affiliated with or
endorsed by Embassy.

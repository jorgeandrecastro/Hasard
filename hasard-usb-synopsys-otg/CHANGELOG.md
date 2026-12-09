# Changelog for hasard-usb-synopsys-otg

## Ecosystem rename - 2026-12-09

### Changed

- Renamed the ecosystem package and Rust library prefix from `hazard3-*` / `hazard3_*` to `hasard-*` / `hasard_*` for `hasard-usb-synopsys-otg`. Package versions are unchanged.
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

<!-- next-header -->
## 0.3.2 - 2026-12-06

### Changed

- Replace ARM build metadata targets with RISC-V and update `hasard-usb-driver` to 0.3.2.

## 0.3.1 - 2026-12-06

### Changed

- Update the optional `hasard-time` dependency to 0.5.1.

## 0.3.0 - 2026-12-01

### Breaking changes

- Update the optional `hasard-time` dependency to 0.5.0.

## 0.2.0 - 2026-12-01

### Breaking changes

- `ControlPipe` is no longer public; the control pipe is part of `Bus`, and `Driver::start()` returns just the `Bus`. A control transfer stage also ends when the bus is suspended or VBUS is removed with VBUS detection enabled.
- Add `tx_fifo_count` to `OtgInstance`. This is the number of TX FIFOs. If there is no free TX FIFO, allocation of an IN endpoint fails. The TX FIFO number is not the endpoint number.

### Changed

- Make `hasard-time` optional for device mode; remote wakeup is supported via `hasard-time`.
- Allow configuration with any `hasard_sync` raw mutex implementation.

### Fixed

- Control transfers longer than 127 bytes. EP0 now sends one packet per transfer because its size registers are only 7 bits wide.
- Clearing an endpoint halt now resets the data toggle to DATA0, as does enabling an endpoint for a new configuration or alternate setting.
- Stalling an IN endpoint with a transfer in flight no longer leaves it permanently unusable.
- Disabling an endpoint now waits for the core to acknowledge, and OUT endpoints are disabled under global OUT NAK.
- A suspend latched before a bus reset no longer wedges enumeration.
- A bus reset now wakes endpoint futures so they observe the endpoint being disabled, and discards data received before the reset.
- A periodic IN transfer future can no longer park forever.
- Later events no longer override earlier ones.
- Correctly work with low-speed devices over high-speed hubs.
- A driver created after a previous one was dropped no longer panics at start.
- An isochronous IN packet that the host did not poll for in its frame is now discarded, with the endpoint disabled and its TX FIFO flushed.
- A bus reset or a new SETUP during a control transfer no longer leaves the device unresponsive.
- The status stage of a control transfer no longer clears NAK on EP0 OUT while the next SETUP is in the RX FIFO.

## 0.1.0 - 2026-12-01

- Initial unofficial Hasard fork of Embassy's `embassy-usb-synopsys-otg` for RISC-V embedded systems.
- Credit Embassy contributors and retain the original MIT OR Apache-2.0 notices; clarify the crates.io description and harmonize README/changelog wording.
- Rename dependencies and the optional time feature to the Hasard namespace.
- Use `hasard-time` 0.4.0 for optional time integration.

## 0.4.0 - 2026-05-28

- **Breaking:** type-erased `State`/`HostState`, non-generic `OtgInstance`/`OtgHostInstance`, endpoint allocation in `State`, const generics removed from device/host drivers. Static state now needs to be constructed as `StateStorage::new()`/`HostStateStorage::new()` and then `as_state()`/`as_host_state()` must be called to obtain the state reference.
- **Breaking:** type-erased `OtgState`/`OtgHostState`, non-generic `OtgInstance`/`OtgHostInstance`, endpoint allocation in `State`, const generics removed from device/host drivers.
- **Breaking:** `OtgInstance::endpoint_count`, `OtgHostInstance::channel_count` have been removed.
- **Breaking:** `endpoint_count`, and `channel_count` parameters have been removed from the interrupt handler functions.
- Allow using 16 host channels

## 0.3.3 - 2026-05-04

- New feature: "host" for embassy-usb-host support
- Implemented remote wakeup support

## 0.3.2 - 2026-03-10

- Disabling an OUT endpoint no longer flushes the TX FIFO of the corresponding IN endpoint
- Upgrade embassy-sync to 0.8.0

## Upstream 0.3.1 - 2025-08-26

- Improve receive performance, more efficient copy from FIFO

## 0.3.0 - 2025-07-22

- Bump `embassy-usb-driver` to v0.2.0

## 0.2.0 - 2024-12-06

- Fix corruption in CONTROL OUT transfers (and remove `quirk_setup_late_cnak`)
- Fix build with `defmt` enabled
- Add USBPHYC clock configuration for H7RS series
- Add support for ISO endpoints
- Add support for a full-speed ULPI mode
- Add OTG core DMA address registers
- Ensure endpoint allocation fails when `endpoint_count < MAX_EP_COUNT`.
- New configuration option: `xcvrdly` (transceiver delay).
- `EpState` now implements `Send` and `Sync`.
- The default value of `vbus_detection` is now `false`.

## 0.1.0 - 2024-04-30

Initial release.

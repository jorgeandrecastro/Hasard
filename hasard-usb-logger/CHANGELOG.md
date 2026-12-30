# Changelog

## 0.4.0 - 2026-12-30

### Changed

- Aligned `hasard-usb` to `0.4.0`.

## Ecosystem rename - 2026-12-09

### Changed

- Renamed the ecosystem package and Rust library prefix from `hazard3-*` / `hazard3_*` to `hasard-*` / `hasard_*` for `hasard-usb-logger`. Package versions are unchanged.
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

<!-- next-header -->
## 0.3.2 - 2026-12-06

### Changed

- Replace ARM build metadata targets with RISC-V and align Hasard dependency versions.

## 0.3.1 - 2026-12-06

### Changed

- Update `hasard-futures` to 0.1.2 and `hasard-usb` to 0.3.1.

## 0.3.0 - 2026-12-01

### Breaking changes

- Update `hasard-usb` to 0.3.0.

## 0.2.0 - 2026-12-01

- `UsbLogger::create_future_from_class()` receives packets of up to 512 bytes.
- Use `hasard-usb` 0.2.0.

## 0.1.0 - 2026-12-01

- Initial unofficial Hasard fork of Embassy's `embassy-usb-logger` for RISC-V embedded systems.
- Credit Embassy contributors and retain the original MIT OR Apache-2.0 notices; clarify the crates.io description and harmonize README/changelog wording.

## 0.6.0 - 2026-03-10

- Fixed panic in `UsbLogger` when usb is disconnected
- Upgrade embassy-usb to 0.6.0
- Upgrade embassy-sync to 0.8.0

## 0.5.1 - 2025-08-26

## 0.5.0 - 2025-07-22

- Update `embassy-usb` to 0.5.0

## 0.4.0 - 2025-01-15

- Update `embassy-usb` to 0.4.0

(skipped v0.3.0 to align version numbers with `embassy-usb`)

## 0.2.0 - 2024-05-20

- Update `embassy-usb` to 0.2.0
- Add support for using an existing USB device ([#2414](https://github.com/embassy-rs/embassy/pull/2414), @JomerDev)
- Fix data loss at `Pipe` wraparound
- Messages that are exactly `MAX_PACKET_SIZE` long are no longer delayed ([#2414](https://github.com/embassy-rs/embassy/pull/2414), @JomerDev)

## 0.1.0 - 2024-01-14

- Initial Release

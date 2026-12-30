# Changelog

## 0.4.0 - 2026-12-30

### Changed

- Aligned `hasard-boot` to `0.4.0` and `hasard-usb` to `0.4.0`.

## Ecosystem rename - 2026-12-09

### Changed

- Renamed the ecosystem package and Rust library prefix from `hazard3-*` / `hazard3_*` to `hasard-*` / `hasard_*` for `hasard-usb-dfu`. Package versions are unchanged.
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

<!-- next-header -->
## 0.3.2 - 2026-12-06

### Changed

- Replace ARM build metadata targets with RISC-V and align Hasard dependency versions.

## 0.3.1 - 2026-12-06

### Changed

- Update `hasard-boot` and `hasard-usb` to 0.3.1.

## 0.3.0 - 2026-12-01

### Breaking changes

- Update `hasard-boot` and `hasard-usb` to 0.3.0.

## 0.2.0 - 2026-12-01

- updated firmware verification to `embassy_crypto`
- Removed `ResetImmediate` and the `cortex-m` and `esp32c3-hal` features.
- Renamed `Reset::sys_reset` to `Reset::reset`.
- Use `hasard-boot` 0.2.0 and `hasard-usb` 0.2.0.

## 0.1.0 - 2026-12-01

- Initial unofficial Hasard fork of Embassy's `embassy-usb-dfu` for RISC-V embedded systems.
- Credit Embassy contributors and retain the original MIT OR Apache-2.0 notices; clarify the crates.io description and harmonize README/changelog wording.

## 0.3.0 - 2026-03-10

- changed: Do not reset in the GetStatus request
- Allow enabling the `application` and `dfu` feature at the same time
- Use standalone DFU class from embassy-usb
- Allow `dfu_mode::Handler::start` to return a `Result` (fail gracefully)
- Upgrade embassy-boot to 0.7.0
- Upgrade embassy-sync to 0.8.0
- Upgrade embassy-usb to 0.6.0

## 0.2.0 - 2025-08-27

- First release with changelog.

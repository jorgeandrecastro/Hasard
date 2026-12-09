# Changelog

## Ecosystem rename - 2026-12-09

### Changed

- Renamed the ecosystem package and Rust library prefix from `hazard3-*` / `hazard3_*` to `hasard-*` / `hasard_*` for `hasard-net-driver-channel`. Package versions are unchanged.
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.5.1 - 2026-12-06

### Changed

- Update `hasard-net-driver` to 0.3.2.

## 0.5.0 - 2026-12-01

### Changed

- Update dependency examples to use `hasard-net-driver-channel` 0.5 and `hasard-net-async` 0.9.

## 0.4.0 - 2026-12-01

### Changed

- Update dependency examples to use `hasard-net-driver-channel` 0.4 and `hasard-net-async` 0.8.

## 0.3.1 - 2026-12-01

### Changed

- Clarify the crates.io description for RISC-V embedded systems, emphasizing async support where relevant.
- Harmonize README and changelog attribution, credits, and original license notices.

## 0.3.0 - 2026-11-28

### Breaking changes

- **Breaking:** rename the Rust library `embassy_net_driver_channel` to `hasard_net_driver_channel`; update imports and macro paths.
- Use matching new Hasard dependency versions where applicable.

### Other changes

- Repository renamed to [`jorgeandrecastro/Hasard`](https://github.com/jorgeandrecastro/Hasard).
- Former `*-riscv` releases remain preserved on crates.io but are yanked and are not recommended for new dependency resolution.

- Rename package `embassy-net-driver-channel-riscv` to `hasard-net-driver-channel`.

## 0.1.0 - 2026-11-22

- Fork as `embassy-net-driver-channel-riscv`, retaining the library name and using `embassy-sync-riscv`.
- Port to the `xarxa-driver` `Driver` trait, replacing `embassy-net-driver`.
- Packets are now owned `PacketBuf`s from the stack's packet pool, passed through plain channels instead of zero-copy channels.
- Runners receive into empty buffers handed out by the stack, taken with `rx_buf`, `try_rx_buf` or `poll_rx_buf`.

The entries below describe the upstream `embassy-net-driver-channel` releases.

## 0.4.0 - 2026-03-11

- Update embassy-sync to 0.8.0

## 0.3.2 - 2025-08-26

## 0.3.1 - 2025-07-16

- Update `embassy-sync` to v0.7.0

## 0.3.0 - 2024-08-05

- Add collapse_debuginfo to fmt.rs macros.
- Update embassy-sync version

## 0.2.0 - 2023-10-18

- Update `embassy-net-driver` to v0.2
- `Runner::new` now takes an `embassy_net_driver::HardwareAddress` parameter.
- `Runner::set_ethernet_address` is now `set_hardware_address`.

## 0.1.0 - 2023-06-29

- First release

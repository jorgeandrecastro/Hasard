# Changelog for hasard-time

## 0.5.3 - 2026-12-30

### Documentation

- Harmonized RP2350 RISC-V branding to Hasard in the crate description,
  README and machine-timer driver documentation. No timer API or
  implementation change.

## Ecosystem rename - 2026-12-09

### Changed

- Renamed the ecosystem package and Rust library prefix from `hazard3-*` / `hazard3_*` to `hasard-*` / `hasard_*` for `hasard-time`. Package versions are unchanged.
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.1/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.5.2 - 2026-12-07

### Changed

- Update `hasard-time-queue-utils` to 0.3.3.

## 0.5.1 - 2026-12-06

### Changed

- Update `hasard-time-queue-utils` to 0.3.2.

## 0.5.0 - 2026-12-01

### Breaking changes

- **Breaking:** make the crate RISC-V only. Remove the ARM CMSDK time driver (`cmsdk` feature, `driver_cmsdk` module),
  the `cortex-m` feature and its optional dependencies (`derive-mmio`, `bitbybit`, `arbitrary-int`, `cortex-m`).
- **Breaking:** remove the WASM time driver (`wasm` feature, `wasm-bindgen` and `web-time` dependencies).
- Remove the ARM and Xtensa build targets from the Embassy build metadata; the build target is now `riscv32imac-unknown-none-elf`.

### Added

- Add the `driver-riscv` feature and the `driver_riscv` module: a time driver for the Hasard machine timer
  (`MTIME` / `MTIMECMP` of the RP2350 SIO block), with a 64-bit counter, no period handling and a lock-free `now()`.
- Set the minimum supported Rust version to 1.85.
- Add `keywords` to the crate metadata.

### Fixed

- Fix mock-driver and std-driver unit tests with the integrated timer queue.

### Notes

- `std`, `mock-driver` and `driver-riscv` each register a global time driver and must not be enabled together.

## 0.4.0 - 2026-12-01

### Changed

- Clarify the crates.io description for RISC-V embedded systems, emphasizing async support where relevant.
- Harmonize README and changelog attribution, credits, and original license notices.
- Align the crate's version series with the Hasard 0.4 release set; the public time API is unchanged.

## 0.3.0 - 2026-11-28

### Breaking changes

- **Breaking:** rename the Rust library `embassy_time` to `hasard_time`; update imports and macro paths.
- Use matching new Hasard dependency versions where applicable.

### Other changes

- Repository renamed to [`jorgeandrecastro/Hasard`](https://github.com/jorgeandrecastro/Hasard).
- Former `*-riscv` releases remain preserved on crates.io but are yanked and are not recommended for new dependency resolution.

## 0.2.0 - 2026-11-18

- Rename package `embassy-time-riscv` to `hasard-time`.

## 0.1.1 - 2026-11-18

- First release of the `embassy-time-riscv` fork: unmodified copy of upstream `embassy-time` from the Embassy `main` branch (changelog of upstream versions omitted), republished so that `embassy-rp-riscv` can be published on crates.io.
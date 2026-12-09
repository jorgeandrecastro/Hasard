# Changelog for hasard-time-driver

## Ecosystem rename - 2026-12-09

### Changed

- Renamed the ecosystem package and Rust library prefix from `hazard3-*` / `hazard3_*` to `hasard-*` / `hasard_*` for `hasard-time-driver`. Package versions are unchanged.
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

<!-- next-header -->

## 0.3.1 - 2026-12-01

### Changed

- Clarify the crates.io description for RISC-V embedded systems, emphasizing async support where relevant.
- Harmonize README and changelog attribution, credits, and original license notices.

## 0.3.0 - 2026-11-28

### Breaking changes

- **Breaking:** rename the Rust library `embassy_time_driver` to `hasard_time_driver`; update imports and macro paths.
- Use matching new Hasard dependency versions where applicable.

### Other changes

- Repository renamed to [`jorgeandrecastro/Hasard`](https://github.com/jorgeandrecastro/Hasard).
- Former `*-riscv` releases remain preserved on crates.io but are yanked and are not recommended for new dependency resolution.

- Rename package `embassy-time-driver-riscv` to `hasard-time-driver`.

## 0.1.1 - 2026-11-18

- Removed the `links = "embassy-time"` manifest key (unused: no `DEP_EMBASSY_TIME_*` variable is consumed in the workspace), so several copies of the crate no longer conflict at resolution time.

## 0.1.0 - 2026-11-18

- First release of the `embassy-time-driver-riscv` fork: unmodified copy of upstream `embassy-time-driver` from the Embassy `main` branch (changelog of upstream versions omitted), republished so that `embassy-rp-riscv` can be published on crates.io.

# Changelog for hasard-futures

## Ecosystem rename - 2026-12-09

### Changed

- Renamed the ecosystem package and Rust library prefix from `hazard3-*` / `hazard3_*` to `hasard-*` / `hasard_*` for `hasard-futures`. Package versions are unchanged.
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).


## 0.1.3 - 2026-12-06

### Changed

- Replace ARM build metadata targets with RISC-V.

## 0.1.2 - 2026-12-06

### Changed

- Correct the README version reference for the 0.1.2 release.

## 0.1.1 - 2026-12-01

### Changed

- Clarify the crates.io description for RISC-V embedded systems, emphasizing async support where relevant.
- Harmonize README and changelog attribution, credits, and original license notices.

## 0.1.0 - 2026-11-28

- Fork `embassy-futures` as `hasard-futures`, with the Rust library name
  `hasard_futures`. Update imports from `embassy_futures`.
- Preserve the futures utilities and their `defmt` and `log` features.

The entries below describe the upstream `embassy-futures` releases.

## Upstream 0.1.2 - 2025-08-26

- Preserve location information for `defmt` in `fmt` calls ([#3085](https://github.com/embassy-rs/embassy/pull/3085))
- Fixed soundness issue in `select_slice` ([#3328](https://github.com/embassy-rs/embassy/pull/3328))
- Added `select5` and `select6` ([#3430](https://github.com/embassy-rs/embassy/pull/3430))
- Added `is_x` methods for all `EitherN` enum variants (#[3650](https://github.com/embassy-rs/embassy/pull/3650))

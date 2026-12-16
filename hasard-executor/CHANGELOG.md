# Changelog for hasard-executor

## 0.5.0

### Added

- New `platform-riscv32-e907` platform feature for T-Head E907 cores (e.g. Bouffalo Lab BL61x): thread-executor idle sleeps with interrupts enabled, because on E907 `wfi` with global interrupts disabled does not wake for pending CLIC interrupts. No backup timer is armed (the BL616 systimer compare trap re-traps at `mret` and starves the main context, verified on hardware); wakeups rely on device interrupt sources. The generic `platform-riscv32` behavior is unchanged.

## Ecosystem rename - 2026-12-09

### Changed

- Renamed the ecosystem package and Rust library prefix from `hazard3-*` / `hazard3_*` to `hasard-*` / `hasard_*` for `hasard-executor`. Package versions are unchanged.
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).


## 0.4.2 - 2026-12-07

### Changed

- Update `hasard-executor-timer-queue` to 0.3.3.

## 0.4.1 - 2026-12-06

### Changed

- Update `hasard-executor-timer-queue` to 0.3.2 and `hasard-unitrait` to 0.3.2.

## 0.4.0 - 2026-12-01

### Breaking changes

- Limit built-in embedded platform support to 32-bit and 64-bit RISC-V; remove support for other embedded architectures.
- Update the README to document the supported targets and host/debug-only platform features.

## 0.3.1 - 2026-12-01

### Changed

- Clarify the crates.io description for RISC-V embedded systems, emphasizing async support where relevant.
- Harmonize README and changelog attribution, credits, and original license notices.

## 0.3.0 - 2026-11-28

### Breaking changes

- **Breaking:** rename the Rust library `embassy_executor` to `hasard_executor`; update imports and macro paths.
- Use matching new Hasard dependency versions where applicable.
- Rename the `embassy-time-driver` feature to `hasard-time-driver`.

### Other changes

- Repository renamed to [`jorgeandrecastro/Hasard`](https://github.com/jorgeandrecastro/Hasard).
- Former `*-riscv` releases remain preserved on crates.io but are yanked and are not recommended for new dependency resolution.

- Rename package `embassy-executor-riscv` to `hasard-executor`.

## 0.1.1 - 2026-11-18

- Depend on `embassy-time-driver-riscv` 0.1.1 (which no longer sets the `links = "embassy-time"` manifest key).

## 0.1.0 - 2026-11-18

- First release of the `embassy-executor-riscv` fork: unmodified copy of upstream `embassy-executor` from the Embassy `main` branch (changelog of upstream versions omitted), republished so that `embassy-rp-riscv` can be published on crates.io.

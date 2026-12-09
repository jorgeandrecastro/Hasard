# Changelog for hasard-executor-timer-queue

## Ecosystem rename - 2026-12-09

### Changed

- Renamed the ecosystem package and Rust library prefix from `hazard3-*` / `hazard3_*` to `hasard-*` / `hasard_*` for `hasard-executor-timer-queue`. Package versions are unchanged.
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

<!-- next-header -->
## 0.3.3 - 2026-12-06

### Changed

- Replace ARM build metadata targets with RISC-V.

## 0.3.2 - 2026-12-06

### Changed

- Update `hasard-unitrait` to 0.3.2.

## 0.3.1 - 2026-12-01

### Changed

- Clarify the crates.io description for RISC-V embedded systems, emphasizing async support where relevant.
- Harmonize README and changelog attribution, credits, and original license notices.

## 0.3.0 - 2026-11-28

### Breaking changes

- **Breaking:** rename the Rust library `embassy_executor_timer_queue` to `hasard_executor_timer_queue`; update imports and macro paths.
- Use matching new Hasard dependency versions where applicable.
- Rename `TimerQueueItem::from_embassy_waker` to `from_hasard_waker`.

### Other changes

- Repository renamed to [`jorgeandrecastro/Hasard`](https://github.com/jorgeandrecastro/Hasard).
- Former `*-riscv` releases remain preserved on crates.io but are yanked and are not recommended for new dependency resolution. - 2026-11-18

- Rename package `embassy-executor-timer-queue-riscv` to `hasard-executor-timer-queue`.

## 0.1.0 - 2026-11-18

- First release of the `embassy-executor-timer-queue-riscv` fork: unmodified copy of upstream `embassy-executor-timer-queue` (changelog of upstream versions omitted), republished so that `embassy-rp-riscv` can be published on crates.io.

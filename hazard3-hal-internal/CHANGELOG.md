# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

<!-- next-header -->
## 0.5.0 - 2026-12-06

### Removed
- Cortex-M support: NVIC `interrupt` module, features `cortex-m`, `riscv` and
  `prio-bits-0` … `prio-bits-8`, dependency `cortex-m`, and the `cortex_m` / `armv*`
  / `has_fpu` build cfgs (`build.rs`, `build_common.rs`).

### Changed
- The RISC-V (Hazard3 Xh3irq) interrupt module is now unconditional.
- `critical-section` is now a mandatory dependency.
- `impl_peripheral!` now qualifies `PeripheralType` with `$crate::`.
- The peripherals-taken guard symbol is renamed `_HAZARD3_DEVICE_PERIPHERALS`.

## 0.4.0 - 2026-12-05

### Changed

- Add proper `# Safety` documentation to unsafe RISC-V interrupt traits and implementations.
- Resolve Clippy documentation warnings in the generated interrupt infrastructure.
- Update the package for the matching `hazard3-rp` 0.7.1 release.

## 0.3.2 - 2026-12-01

### Changed

- Clarify the crates.io description for RISC-V embedded systems, emphasizing async support where relevant.
- Harmonize README and changelog attribution, credits, and original license notices.

## 0.3.1 - 2026-11-28

### Breaking changes

- **Breaking:** rename the Rust library `embassy_hal_internal` to `hazard3_hal_internal`; update imports and macro paths.
- Use matching new Hazard3 dependency versions where applicable.

### Other changes

- Repository renamed to [`jorgeandrecastro/Hazard3`](https://github.com/jorgeandrecastro/Hazard3).
- Former `*-riscv` releases remain preserved on crates.io but are yanked and are not recommended for new dependency resolution. - 2026-11-18

- Rename package `embassy-hal-internal-riscv` to `hazard3-hal-internal`.

## 0.1.0 - 2026-11-18

- First release of the `embassy-hal-internal-riscv` fork, based on upstream `embassy-hal-internal` 0.5.0 (changelog of upstream versions omitted).
- Add RISC-V support behind the `riscv` feature (`interrupt_riscv`: machine external interrupt dispatch and `enable_external_irq`).
- Removed the unused `ratio` module.
- Removed the `drop` module (`OnDrop`, `DropBomb`). Use `core::mem::DropGuard` (Rust 1.100) instead.

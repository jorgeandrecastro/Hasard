# Changelog for hazard3-embedded-hal

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.5.2 - 2026-12-06

### Changed

- Replace ARM build metadata targets with RISC-V and update `hazard3-futures` to 0.1.3.

## 0.5.1 - 2026-12-06

### Changed

- Update the optional `hazard3-time` dependency to 0.5.1.
- Update `hazard3-futures` to 0.1.2.

## 0.5.0 - 2026-12-01

### Breaking changes

- Update the optional `hazard3-time` dependency to 0.5.0.

## 0.4.0 - 2026-12-01

### Breaking changes

- Update the optional `hazard3-time` dependency to 0.4.0; use compatible Hazard3 crate versions together.

### Changed

- Clarify the crates.io description for RISC-V embedded systems, emphasizing async support where relevant.
- Harmonize README and changelog attribution, credits, and original license notices.

## 0.3.0 - 2026-11-28

### Breaking changes

- **Breaking:** rename the Rust library `embassy_embedded_hal` to `hazard3_embedded_hal`; update imports and macro paths.
- Replace `embassy-futures` with `hazard3-futures` 0.1.
- Use matching new Hazard3 dependency versions where applicable.

### Other changes

- Repository renamed to [`jorgeandrecastro/Hazard3`](https://github.com/jorgeandrecastro/Hazard3).
- Former `*-riscv` releases remain preserved on crates.io but are yanked and are not recommended for new dependency resolution. - 2026-11-18

- Rename package `embassy-embedded-hal-riscv` to `hazard3-embedded-hal`.

## 0.1.0 - 2026-11-18

- First release of the `embassy-embedded-hal-riscv` fork: unmodified copy of upstream `embassy-embedded-hal` from the Embassy `main` branch (changelog of upstream versions omitted), republished so that `embassy-rp-riscv` can be published on crates.io.

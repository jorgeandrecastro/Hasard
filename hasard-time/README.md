# hasard-time

> **Published replacement:** `hasard-time` replaces the formerly published `embassy-time-riscv`.
> See the project repository for the publication status of the Hasard packages.
> Upstream license and attribution notices are retained.

[![Crates.io](https://img.shields.io/crates/v/hasard-time.svg)](https://crates.io/crates/hasard-time)
[![docs.rs](https://docs.rs/hasard-time/badge.svg)](https://docs.rs/hasard-time)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20or%20Apache--2.0-blue.svg)](https://opensource.org/licenses/MIT)

> **Unofficial, RISC-V-first fork.** `hasard-time` is an independent fork of [`embassy-time`](https://github.com/embassy-rs/embassy/tree/main/embassy-time)
> taken from the Embassy `main` branch, maintained by [Jorge Andre Castro](https://github.com/jorgeandrecastro) at
> <https://github.com/jorgeandrecastro/Hasard>. It was originally republished under another name because [`hasard-rp`](https://crates.io/crates/hasard-rp)
> needs the unreleased changes of `main`, and crates.io does not accept git dependencies.
> Add `hasard-time` directly in Cargo.toml and import it as `hasard_time`.
> **Use the `hasard-*` versions of the forked crates together** (`hasard-time`, `hasard-executor`, `hasard-sync`, ...) to avoid duplicate/incompatible copies in your build.

Timekeeping, delays and timeouts.

Timekeeping is done with elapsed time since system boot. Time is represented in
ticks, where the tick rate is defined either by the driver (in the case of a fixed-rate
tick) or chosen by the user with a [tick rate](#tick-rate) feature. The chosen
tick rate applies to everything in `hasard-time` and thus determines the maximum
timing resolution of <code>(1 / tick_rate) seconds</code>.

Tick counts are 64 bits. The default tick rate of 1 MHz supports
representing time spans of up to ~584558 years, which is big enough for all practical
purposes and allows not having to worry about overflows.

## Version 0.5.2

Version 0.5.3 is a documentation-only patch release for Hasard branding.
Version 0.5.2 updates `hasard-time-queue-utils` to 0.3.3.

## Version 0.5.0

This release makes the crate RISC-V only.

- **Breaking:** the ARM CMSDK driver (`cmsdk` feature, `driver_cmsdk` module), the `cortex-m`
  feature and the WASM driver (`wasm` feature) were removed.
- **New:** `driver-riscv` feature, a time driver for the Hasard machine timer
  (`MTIME` / `MTIMECMP` of the RP2350 SIO block).
- The public time API (`Instant`, `Duration`, `Timer`, `Ticker`, ...) is unchanged.
- Minimum supported Rust version: 1.85 (edition 2024).

```toml
[dependencies]
hasard-time = { version = "0.5", features = ["driver-riscv"] }
```

When upgrading from 0.2.x or earlier, note that 0.3.0 renamed the Rust library
from `embassy_time` to `hasard_time`. Use compatible versions of the other
Hasard crates together.

## Global time driver

The `hasard-time` crate is backed by a global "time driver" specified at build time.
Only one driver can be active in a program, so the `std`, `mock-driver` and `driver-riscv`
features must not be combined.

All methods and structs transparently call into the active driver. This makes it
possible for libraries to use `hasard_time` in a driver-agnostic way without
requiring generic parameters.

For more details, check the [`hasard_time_driver`](https://crates.io/crates/hasard-time-driver) crate.

### RISC-V driver

With the `driver-riscv` feature, the driver uses the 64-bit machine timer. There is no overflow
handling and `now()` does not need a critical section.

```rust,ignore
// Start the 1 µs tick generator of the RP2350 first, then:
hasard_time::driver_riscv::init(1_000_000, false);

// Route the machine timer interrupt to the driver:
#[unsafe(no_mangle)]
extern "C" fn MachineTimer() {
    unsafe { hasard_time::driver_riscv::on_interrupt() };
}
```

Global interrupts (`mstatus.MIE`) are left to the executor or the application.

## Instants and Durations

[`Instant`] represents a given instant of time (relative to system boot), and [`Duration`]
represents the duration of a span of time. They implement the math operations you'd expect,
like addition and subtraction.

## Delays and timeouts

[`Timer`] allows performing async delays. [`Ticker`] allows periodic delays without drifting over time.

An implementation of the `embedded-hal` delay traits is provided by [`Delay`], for compatibility
with libraries from the ecosystem.

## Wall-clock time

The `hasard-time` crate deals exclusively with a monotonically increasing tick count.
Therefore it has no direct support for wall-clock time ("real life" datetimes
like `2021-08-24 13:33:21`).

If persistence across reboots is not needed, support can be built on top of
`hasard_time` by storing the offset between "seconds elapsed since boot"
and "seconds since unix epoch".

## Acknowledgements

This crate is part of Hasard, an unofficial, independent RISC-V-first fork of the
[Embassy project](https://github.com/embassy-rs/embassy). Credit for the original work remains
with Embassy and its contributors. The original MIT OR Apache-2.0 terms and copyright notices
are retained (see `LICENSE-MIT` and `LICENSE-APACHE`). Hasard is not affiliated with or
endorsed by Embassy.
Thank you to the Embassy team and contributors for their work.
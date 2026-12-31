# Changelog for hasard-rp

## 0.15.4 - 2026-12-31

### Fixed

- `time_driver`: clear stale pending TIMER0 alarm IRQ before enabling (avoids spurious first wake).

### Changed

- Internal: split `i2c`/`i2c_slave` into modular submodules (no public API change).

## 0.15.3 - 2026-12-31

### Fixed

- `dormant::go_dormant()`: detect rejected POWMAN requests (`bad_sw_req` / `bad_hw_req` / `req_ignored` / `pwrup_while_waiting`) and return `RequestRejected` instead of looping silently.
- `dormant::current_pwrup_req()`: read typed `current_pwrup_req` field.

## 0.15.2 - 2026-12-30

### Fixed

- Removed unused dormant alarm/pwrup helper functions (clippy clean).

## 0.15.1 - 2026-12-30

### Added

- `dormant` (experimental, opt-in): `woke_from_dormant()` and
  `read_scratch()`/`write_scratch()` helpers (POWMAN scratch retained across
  dormant wake reboot) for reboot+state "resume" POC flows.

## 0.15.0 - 2026-12-30

### Changed

- `dormant` module is now behind opt-in feature `dormant` (experimental;
  not power-measured/oscilloscope-validated).

### Fixed

- `dormant`: decode POWMAN wake source as bitmask/raw values (RP2350 reports
  bit6=alarm, bit1=pwrup0 etc.), and reject `go_dormant()` when a wake source is
  already pending (`WakeAlreadyPending`).

## 0.14.3 - 2026-12-30

### Added

- `dormant` module (RP2350 POWMAN, level-2 deep sleep): configure GPIO/QSPI
  wake sources (`GpioWake`, slot 0..3), read wake source state, and request
  switched-core dormant power-down via `go_dormant()` with SRAM/XIP retention
  options. Wake restarts via normal boot flow (no resume). AON timer dormant
  wake uses existing `aon_timer` `AlarmWakeMode::DormantOnly/Both` (LPOSC).

## 0.14.2 - 2026-12-30

### Fixed

- Thread executor pender: return after same-core thread wake when
  `executor-interrupt` is also enabled (prevents fallthrough).

### Documentation

- Documented that `low-power-idle` applies to the thread executor idle loop.

## 0.14.1 - 2026-12-30

### Fixed

- `low-power-idle`: fixed same-core software wake race in thread executor by
  using a per-core pending flag around `h3.block` (`wfe`) sleep; timer/IRQ
  wakeups unchanged.

### Notes

- Hardware smoke-tested on Pico 2 (RP2350): LED heartbeat stays regular and
  SSD1306 `tick` counter increments from both timer and same-core `Signal` wake.
  No oscilloscope/current measurement was performed.

## 0.14.0 - 2026-12-30

### Added

- `low-power-idle` feature (opt-in, default off): thread executor idles with
  standard RISC-V `WFI` instead of Hazard3 `h3.block`, for lower idle power
  without changing default behavior.

### Notes

- Hardware smoke-tested on Pico 2 (RP2350): onboard LED heartbeat stays regular
  (timer wakeups work). No oscilloscope/current measurement was performed; power
  draw improvement is expected from `WFI` but not measured here.

### Documentation

- Removed old public branding from `hasard-rp` user documentation and source
  comments; retained technical names such as `h3.block`, `h3.unblock` and
  `Xh3irq` where they identify actual instructions or interfaces.

## 0.13.3

### Added

- OTP API helpers for user-page provisioning: `PageLockPolicy`/`LockPermission`,
  page/row helpers (`page_row`, `page_lock1_row`, `FIRST_USER_PAGE`), decoded
  lock reads (`read_page_lock_policy`), and validated lock programming
  (`write_page_lock_policy`, `lock_page_secure_read_only`) with 0->1 bit checks.

### Changed

- `otp-crypto` template uses the new OTP helpers for page-3 lock programming.

### Documentation

- Documented secure OTP key storage in the README: first user page (page 3),
  `PAGEn_LOCK1` row encoding and permanent page-lock policy byte fields
  (`LOCK_S`, `LOCK_NS`, `LOCK_BL`), plus the `unstable-pac` `OTP.sw_lock`
  runtime lock.

## 0.13.1

### Fixed

- `sha256` / `crypto-sha256` / `crypto-hmac-sha256`: do not touch `RESETS`
  from the SHA-256 driver. The accelerator is already out of reset at boot;
  resetting it while I2C/timer peripherals are active could wedge them.
- `reset()` now asserts only the requested peripheral bits (`modify`) instead
  of overwriting the whole `RESETS` register.

### Documentation

- Documented why the SHA-256 driver must not reset the accelerator while other
  peripherals are running.
- Documented the crypto feature flags (`crypto-rng`, `crypto-sha256`,
  `crypto-hmac-sha256`) and the SHA-256, TRNG and `hasard-crypto` APIs.

## 0.13.0

### Added

- `crypto-hmac-sha256` global driver (HMAC-SHA-256 on RP2350 SHA-256 HW accelerator).

## 0.12.0

### Added

- `hasard-crypto` driver glue: `crypto-rng` (RP2350 TRNG as global RNG) and `crypto-sha256` (SHA-256 HW accelerator as global SHA-256). (re-release to ensure inclusion)

## 0.11.0 - 2026-12-30

### Changed

- Aligned `hasard-embedded-hal` to `0.5.3`.

## 0.11.0

### Added

- `hasard-crypto` driver glue: `crypto-rng` (RP2350 TRNG as global RNG) and `crypto-sha256` (SHA-256 HW accelerator as global SHA-256).

## 0.10.0

### Added

- SHA-256 hardware accelerator driver (`sha256` module, `SHA256` peripheral singleton).

## 0.9.4

### Changed

- Add a `hasard-cli` quickstart to the README and align its executor example
  with the HAL dependency.

## 0.9.3

### Changed

- Align dependency versions, including `hasard-executor` 0.5.1,
  `hasard-sync` 0.3.2 and `hasard-time` 0.5.2.

## 0.9.2

### Changed

- Require `hasard-executor` 0.5.0 for the `executor-thread` /
  `executor-interrupt` features (the `platform-riscv32` behavior used by
  the RP2350 is unchanged; the generic RISC-V platform just moved to a
  new minor version).

## Ecosystem rename - 2026-12-09

### Changed

- Renamed the ecosystem package and Rust library prefix from `hazard3-*` / `hazard3_*` to `hasard-*` / `hasard_*` for `hasard-rp`. Package versions are unchanged.
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),  
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.9.1 - 2026-12-06

### Removed

- ARM-specific PSRAM and RP2350 ROM implementations.

### Changed

- Align Hasard dependency versions with the current patch releases.

## 0.9.0 - 2026-12-06

### Removed

- The `riscv` feature; Hasard RISC-V interrupt support is unconditional.

### Changed

- Update `hasard-hal-internal` to 0.5.0.

### Fixed

- Enable the inter-core FIFO handler for `executor-interrupt` without requiring `rt`.
- Make the interrupt linker script available unconditionally.

## 0.8.2 - 2026-12-06

### Changed

- Update `hasard-embedded-hal` to 0.5.1, `hasard-executor` to 0.4.1, `hasard-futures` to 0.1.2, `hasard-time` to 0.5.1, and `hasard-time-queue-utils` to 0.3.2.

## 0.8.1 - 2026-12-05

### Fixed

- Export `pio_programs::st7789v`, which was omitted from the 0.8.0 module declarations.

## 0.8.0 - 2026-12-05

### Behaviour changes

- `PioBatch::execute` now resets its pending restart and enable masks after applying
  them. Reusing a batch no longer replays earlier operations.
- `PioBatch::set_enable` now honours the last call for a given state machine
  (enabling then disabling the same state machine no longer leaves it enabled).
- `StateMachine::set_tx_threshold`, `set_rx_threshold` and `set_thresholds` now accept 32,
  matching `StateMachine::set_config` (32 is encoded as 0 by the hardware).

### Added

- Experimental PIO driver for ST7789V LCD controllers. The `pio_programs::st7789v`
  module was accidentally not exported in 0.8.0; this is fixed in 0.8.1.
  A two-instruction PIO program generates SCK (side-set) and MOSI (SPI mode 0, MSB first,
  8 bits per FIFO word); `DC`, `CS` and `RST` are plain GPIOs. Provides `PioSt7789vProgram`,
  `PioSt7789v`, `DisplayConfig` (`square_240`, `rect_240x320`), `init`, `set_window`,
  `fill_rect`, `fill_screen`, `write_pixels` and a DMA variant, `write_pixels_dma`.
  Not yet validated on hardware.
- `PioBatch::restart_sm`: restart state machines (`CTRL.SM_RESTART`). The batch had an
  `sm_restart` field that no method ever set; `PioBatch::restart` is unchanged and still
  restarts the clock dividers.

### Changed

- Split the 1500-line `pio/mod.rs` into a `pio/` module directory: `config`, `irq`, `fifo`,
  `pin`, `state_machine`, `common`, `batch` and `instance`. Public paths under
  `hasard_rp::pio` are unchanged, every public type is re-exported from `pio`.
- Remove the `cfg(feature = "_rp235x")` gates in the PIO driver: the crate is RP235x-only,
  and `set_config` already used the gated variants unconditionally.
- Implement `From<StatusN> for ExecctrlStatusN` instead of `Into`.
- Split `StateMachine::set_config` (about 150 lines) into validation, shift control,
  pin control (GPIOBASE handling) and exec control steps. Behaviour is unchanged.
- Factor the GPIOBASE pin-offset computation, previously repeated in three places, into
  a single helper shared by `Pin::set_input_sync_bypass` and `StateMachine`.
- Generate the four FDEBUG "read then clear" accessors (`stalled`, `underflowed`,
  `overflowed`) with one macro.
- `set_pin_dirs` and `set_pins` build their `SET` instructions with
  `InstructionOperands::SET` instead of hand-written opcodes.
- The PIO interrupt handler now visits only the pending bits instead of testing all 12.
- `used_pins` registration uses an atomic `fetch_or` instead of a separate load and store.
- Replace the magic user count of `Pio::new` with a named constant.

### Fixed

- `set_config` panic message underflowed (`u8`) when a pin range was empty (the default
  configuration), turning the intended panic into a second one.
- `on_pio_drop` could underflow the user counter.
- Documentation: `Pin::set_input_inversion` was described as an input sync bypass, and
  `StateMachine::get_rx_threshold` as a TX threshold.

## 0.7.1 - 2026-12-05

### Changed

- Resolve Clippy warnings across the RP2350 RISC-V HAL, including range checks,
  USB waker initialization, flash chunk iteration, stack guard result types and
  unsafe-function documentation.
- Split the remaining PSRAM ID-read implementation so RISC-V code does not
  retain unreachable ARM-only variables or expressions.
- Update `hasard-hal-internal` to 0.4.0 for the corrected RISC-V interrupt
  documentation.

## 0.7.0 - 2026-12-01

### Breaking changes

- Add a choice of global time driver. `time-driver` (the `TIMER0` based driver) stays the default,
  and the new `time-driver-mtime` feature selects the RISC-V machine timer instead.
- Only one global time driver can be active: `time-driver` and `time-driver-mtime` cannot be
  combined with each other (compile error), nor with `hasard-time`'s `driver-riscv`, `std` or
  `mock-driver` features.

### Added

- `time-driver-mtime` feature: alternative time driver based on the RISC-V machine timer
  (`MTIME` / `MTIMECMP`, through `hasard-time`'s `driver-riscv`). It leaves `TIMER0` and its IRQs
  free for the application, and its 64-bit compare value needs no re-arming for far-away alarms.
  Experimental: use it from a single core.
- Start the RISC-V tick generator (1 tick per µs) in `clocks::init`, next to the `TIMER0` and
  watchdog ones. `MTIME` depends on it.

### Changed

- Split the 1400-line `clocks.rs` into a `clocks/` module directory (`config`, `sources`, `osc`,
  `pll`, `voltage`, `setup`, `state`, `pins`, `rng`). The public API and paths are unchanged.
- Remove the commented-out GPIN clock-source code from the clock configuration.
- Fix remaining `embassy-rp` / `embassy-hal-internal` mentions in the crate documentation.

### Credits

- Thanks to [mschnell1](https://github.com/mschnell1) for the idea of leaving the choice of
  `TIMER0` to the application instead of always reserving it for the time driver.

## 0.6.0 - 2026-12-01

### Breaking changes

- Update `hasard-time` from 0.4 to 0.5. Its ARM CMSDK and WASM drivers and
  their associated features and dependencies have been removed.
- Update `hasard-embedded-hal` to 0.5.0.

### Time dependency

- `hasard-time` 0.5 adds an optional RISC-V machine-timer driver, requires Rust
  1.85, updates its build metadata and keywords, and fixes mock and std driver tests.
- Select only one global time driver: the `hasard-rp` `time-driver` feature
  cannot be combined with `hasard-time`'s `driver-riscv`, `std`, or `mock-driver`.

## [0.5.2] - 2026-12-01

### Changed
- Removed all ARM / Cortex-M compatibility code.
- Enforced RISC-V-only ROM lookup functions.
- Replaced `FUNC_ARM_SEC_RISCV` with `FUNC_RISCV`.
- Updated RP2350 Boot ROM lookup addresses for RISC-V.
- Simplified ROM function table selection and lookup logic.

### Removed
- ARM Secure and Non-Secure ROM lookup flags.
- ARM-specific ROM functions (`*_ns`).
- ARM-only security APIs, including `set_ns_api_permission`.
- Architecture-specific ARM conditional compilation branches.

### Preserved
- RP2350 Hasard RISC-V Boot ROM APIs.
- Flash operations, OTP access and reboot functions.
- Partition table and system information APIs.
- RISC-V-specific `set_bootrom_stack`.

### Compatibility
- RISC-V only (`riscv32imac-unknown-none-elf`).
- No ARM / Cortex-M support.

## 0.5.1 - 2026-12-01

### Changed

- Remove the ARM assembly implementation of the BOOTSEL helper. The RAM-placed
  fallback is now unconditional and remains unimplemented on RISC-V.

## 0.5.0 - 2026-12-01

### Breaking changes

- Update the optional `hasard-executor` and the `hasard-time` dependencies to 0.4.0, and `hasard-embedded-hal` to 0.4.0; applications enabling executor integration must use the matching Hasard executor release.

### Changed

- Clarify the crates.io description for RISC-V embedded systems, emphasizing async support where relevant.
- Harmonize README and changelog attribution, credits, and original license notices.

## 0.4.0 - 2026-11-28

### Breaking changes

- **Breaking:** rename the Rust library `embassy_rp` to `hasard_rp`; update imports and macro paths.
- Replace `embassy-futures` with `hasard-futures` 0.1 and update `hasard-embedded-hal` to 0.3.
- Use matching new Hasard dependency versions where applicable.

### Other changes

- Repository renamed to [`jorgeandrecastro/Hasard`](https://github.com/jorgeandrecastro/Hasard).
- Former `*-riscv` releases remain preserved on crates.io but are yanked and are not recommended for new dependency resolution.

- Rename package `embassy-rp-riscv` to `hasard-rp`.
- Include the interrupt fallback linker script required to link RISC-V applications.

## 0.2.0 - 2026-11-21

**RISC-V only: all Cortex-M and RP2040 support has been removed.**

### Removed

- Remove the Cortex-M and RP2040 features and dependencies.
- Remove the Cortex-M CPU primitives and startup implementation.
- Remove the obsolete `SIO_IRQ_PROC1` interrupt reference from the multicore implementation.

### Changed

- Enable the `riscv` feature by default.
- Reject RP2040 and non-RISC-V targets at compile time.
- Depend on `rp-pac-riscv` 0.2, which no longer provides the Cortex-M interrupt vector table (`_vectors.rs`, `__INTERRUPTS`, `Vector`). RISC-V trap and interrupt handling is delegated to the RISC-V runtime.
- Update the RP235x multicore implementation to use the RISC-V `SIO_IRQ_FIFO` interrupt instead of the unavailable `SIO_IRQ_PROC1` symbol.
- Preserve the inter-core FIFO mechanism used by `spawn_core1`, `pause_core1` and `resume_core1`.

### Validation

- Successfully compile for RP2350A (`rp235xa`) on `riscv32imac-unknown-none-elf`.
- Successfully compile for RP2350B (`rp235xb`) on `riscv32imac-unknown-none-elf`.
- Validate both configurations with the `riscv`, `rt` and `time-driver` features enabled.

### Development

The following commands are used to validate the crate on the Hasard target (`riscv32imac-unknown-none-elf`):

```sh
# RP2350A
cargo check \
    --target riscv32imac-unknown-none-elf \
    --no-default-features \
    --features "rp235xa riscv rt time-driver"

# RP2350B
cargo check \
    --target riscv32imac-unknown-none-elf \
    --no-default-features \
    --features "rp235xb riscv rt time-driver"

# RP2350A, release profile
cargo check --release \
    --target riscv32imac-unknown-none-elf \
    --no-default-features \
    --features "rp235xa riscv rt time-driver"

# RP2350A, machine timer driver (leaves TIMER0 free)
cargo check \
    --target riscv32imac-unknown-none-elf \
    --no-default-features \
    --features "rp235xa riscv rt time-driver-mtime"
```

## 0.1.1 - 2026-11-18

- Depend on `embassy-time-driver-riscv` 0.1.1 (which no longer sets the `links = "embassy-time"` manifest key).

## 0.1.0 - 2026-11-18

- First release of the `embassy-rp-riscv` fork, based on upstream `embassy-rp` 0.10.0 (changelog of upstream versions omitted).
- Add RISC-V (RP2350 Hasard) support behind the `riscv` feature.
- Remove the `embassy-crypto-rng` feature.
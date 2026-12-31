# hasard-rp

> **Published replacement:** `hasard-rp` replaces the formerly published `embassy-rp-riscv`.
> See the project repository for the publication status of the Hasard packages.
> Upstream license and attribution notices are retained. The new Rust library name
> applies to future releases.

Part of the [Hasard](https://github.com/jorgeandrecastro/Hasard) ecosystem.
The fastest way to start a Pico 2 (Hasard RISC-V) project is
[`hasard-cli`](../hasard-cli/):

```sh
cargo install hasard-cli
hasard-cli new my-pico2 --chip pico2 --example quirky
cd my-pico2 && ./flash.sh
```

[![Crates.io](https://img.shields.io/crates/v/hasard-rp.svg)](https://crates.io/crates/hasard-rp)
[![docs.rs](https://docs.rs/hasard-rp/badge.svg)](https://docs.rs/hasard-rp)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20or%20Apache--2.0-blue.svg)](https://opensource.org/licenses/MIT)

> **Unofficial, RISC-V-first fork.** This is an independent fork of selected
> [Embassy](https://github.com/embassy-rs/embassy) crates, maintained by
> [Jorge Andre Castro](https://github.com/jorgeandrecastro) at <https://github.com/jorgeandrecastro/Hasard>.
> It focuses on RISC-V support, including the RP2350 Hasard cores. Credit for the
> original work belongs to Embassy and its contributors. The original MIT OR
> Apache-2.0 license terms and copyright notices are retained. Hasard is not
> affiliated with or endorsed by Embassy.

![RP2350 running Hasard-RISC-V](../hasard-rp-riscv-test.jpeg)

HALs implement safe, idiomatic Rust APIs to use the hardware capabilities, so raw register manipulation is not needed.

The hasard-rp HAL targets the RP235x microcontroller's Hasard RISC-V cores. The HAL implements both blocking and async APIs
for many peripherals. The benefit of using the async APIs is that the HAL takes care of waiting for peripherals to
complete operations in low power mode and handling interrupts, so that applications can focus on more important matters.

* [hasard-rp on crates.io](https://crates.io/crates/hasard-rp)
* [Documentation](https://docs.rs/hasard-rp)
* [Source](https://github.com/jorgeandrecastro/Hasard/tree/main/hasard-rp)
* [Examples](https://github.com/jorgeandrecastro/Hasard/tree/main/examples/rp/src/bin)
* [Changelog](./CHANGELOG.md)

## Dormant deep sleep (RP2350, experimental)

Enable feature `dormant` (opt-in). `hasard_rp::dormant` provides a minimal
POWMAN level-2 dormant API (`go_dormant`) with optional SRAM/XIP retention and
GPIO/AON-timer wake sources. Wake restarts through normal boot flow (no
resume). Functional smoke-tested, but **not validated with
oscilloscope/current measurement**.

Wake mode note (GPIO): `Level` wakes while the pin is already in the selected
level (but `go_dormant()` refuses if a wake is already pending; release/re-arm
first). `Edge` wakes only on a transition, so holding the pin low before
dormant entry will not wake by itself.

## Version 0.13.3

Documents secure OTP key storage: the `otp` module read/write helpers, the first
user OTP page (page 3, rows `0xC0..0xFF`), and the page-lock row encoding
(`PAGE3_LOCK1` at row `0xF87`, 3-way majority vote, `LOCK_S`/`LOCK_NS`/`LOCK_BL`).
Enable `unstable-pac` to use `OTP.sw_lock(n)` for runtime locking. The
`pico2/otp-crypto` template in `hasard-cli` 0.120.0 demonstrates provisioning a
random key and permanently locking the page.

## Version 0.13.1

Fixes the SHA-256 driver so it no longer touches `RESETS` while other
peripherals (I2C, timer) are active; the RP2350 SHA-256 accelerator is already
out of reset at boot. `reset()` now asserts only the requested peripheral bits
instead of overwriting the whole `RESETS` register. This fixes a lockup where
calling `Sha256::new()` during an active I2C/OLED session could freeze the
display after `UID OK` (the other known cause of that symptom is a Rust
`copy_from_slice` length panicking in the firmware; see
`hasard-cli/templates/pico2/otp-crypto/README.md`).

## Version 0.13.0

The README includes a `hasard-cli` quickstart for Pico 2 projects. Adds the
`crypto-hmac-sha256` global driver.

## Version 0.9.1

The RP2350 ROM and PSRAM paths no longer include ARM-specific implementations.
The PSRAM host fallback remains available for host builds.

## Version 0.9.0

Version 0.9.0 uses `hasard-hal-internal` 0.5.0 and removes the `riscv`
feature. Hasard RISC-V interrupt support is unconditional. The `executor-interrupt`
feature supports inter-core wakeups without requiring `rt`.

## Version 0.8.2

Version 0.8.2 updates the dependency set to `hasard-time` 0.5.1,
`hasard-embedded-hal` 0.5.1, `hasard-executor` 0.4.1, `hasard-futures` 0.1.2
and `hasard-time-queue-utils` 0.3.2.

## Version 0.8.1

Version 0.8.1 exports `pio_programs::st7789v`, which was accidentally omitted
from the 0.8.0 module declarations. The ST7789V PIO driver remains experimental.

`hasard-rp` 0.8.0 keeps the dependency set of 0.7.x: `hasard-time` 0.5,
`hasard-embedded-hal` 0.5 and `hasard-hal-internal` 0.4. If your application
enables executor integration, use `hasard-executor` 0.4; its built-in embedded
platforms support RISC-V 32-bit and 64-bit targets.

Version 0.8.0 refactors the PIO driver. The former single `pio/mod.rs` (about
1500 lines) is split into focused modules (`config`, `irq`, `fifo`, `pin`,
`state_machine`, `common`, `batch` and `instance`). Public paths under
`hasard_rp::pio` are unchanged: every public type is re-exported from `pio`.
The release also fixes several PIO bugs (`PioBatch`, FIFO threshold limits,
a panic-message underflow, a pin-drop underflow) and includes an experimental
ST7789V LCD driver, exported as `pio_programs::st7789v` starting in 0.8.1.

Behaviour change: `PioBatch::execute` now clears its pending changes once
applied, so a batch can be reused without replaying earlier operations. See the
[changelog](./CHANGELOG.md) for the full list.

Version 0.8.0 preserves the choice between the TIMER0 and RISC-V machine-timer
global time drivers introduced in 0.7.0. These features are mutually exclusive;
see [`hasard-time` time driver](#hasard-time-time-driver). Clock initialization
starts the RISC-V tick generator.

The `hasard-time` 0.5 dependency (introduced in 0.6.0) removed the ARM CMSDK
and WASM time drivers and their features, and added the optional `driver-riscv`
machine-timer driver for RP2350. It requires Rust 1.85 and uses RISC-V build
metadata. The `std` and `mock-driver` features remain available for host
environments and testing.

The ARM BOOTSEL assembly helper has been removed. The RAM-placed fallback is
unimplemented, so calling `is_bootsel_pressed` on RISC-V panics.

## Package name migration (0.4.0)

The Rust library was renamed from `embassy_rp` to `hasard_rp` in 0.4.0.
Update imports and macro paths; this is a source-breaking change. For current
releases, use the 0.9 package directly without a `package` alias:

```toml
[dependencies]
hasard-rp = "0.9"
```

Use compatible versions of the other Hasard crates together; older releases may use different library names.
The HAL now uses `hasard-futures` rather than `embassy-futures`.

## RISC-V support (RP2350 Hasard)

The RP2350 has two Arm Cortex-M33 cores **and** two Hasard RISC-V cores (you pick one pair at boot). Upstream `embassy-rp` only
supports the Arm cores. This fork targets **only** the Hasard cores; use upstream `embassy-rp` for Arm and for the RP2040.

### What this fork does

* **RISC-V only (since 0.2.0).** All Cortex-M and RP2040 features, dependencies, CPU primitives and startup code have been removed. The crate rejects RP2040 and non-RISC-V targets at compile time.
* `cpu.rs`: Hasard CPU primitives (`nop`, `delay`, `sev`, `wfe`, interrupt enable/disable...).
* `arch.rs`: Hasard startup code. `install_core0_stack_guard()` is a no-op returning `Ok(())` (no MPU/MSPLIM).
* Interrupts through the Hasard `Xh3irq` extension (custom CSRs `meiea`, `meipa`, `meifa`, `meipra`, `meinext`), provided by [`hasard-hal-internal`](https://crates.io/crates/hasard-hal-internal). `hasard_rp::init()` enables machine external interrupts.
* Time driver ported to RISC-V.
* Multicore ported to RISC-V: `spawn_core1`, `pause_core1` and `resume_core1` rely on the inter-core FIFO, which uses the RISC-V `SIO_IRQ_FIFO` interrupt (the Arm-only `SIO_IRQ_PROC1` reference was removed in 0.2.0).

### Supported chips and features

| Feature | Description |
|---|---|
| `rp235xa` | RP2350A / RP2354A |
| `rp235xb` | RP2350B / RP2354B |
| `rt` | Runtime support |
| `time-driver` | Use TIMER0 alarm 0 as the `hasard-time` driver (1 MHz) |
| `time-driver-mtime` | Use the RISC-V machine timer as the `hasard-time` driver (1 MHz); experimental, single-core only |
| `critical-section-impl` | Provide a `critical-section` implementation |
| `imagedef-none` | Do not embed an image definition (provided by `rp2350-riscv-linker`) |
| `defmt` | `defmt` logging support |
| `unstable-pac` | Expose the PAC |
| `crypto-rng` | Register the RP2350 TRNG as the global `hasard-crypto` RNG |
| `crypto-sha256` | Register the SHA-256 HW accelerator as the global `hasard-crypto` SHA-256 driver |
| `crypto-hmac-sha256` | Register HMAC-SHA-256 on the SHA-256 HW accelerator (implies `crypto-sha256`) |
| `low-power-idle` | Low-power thread-executor idle (`h3.block/wfe` + wake flag, opt-in, default off; LED+OLED smoke-tested on Pico 2, no current measurement) |

You must select exactly one chip feature (`rp235xa` or `rp235xb`).

### Usage

Select the chip:

```toml
[dependencies]
hasard-rp = { version = "0.13", features = ["rp235xa", "time-driver", "critical-section-impl", "imagedef-none"] }
rp2350-riscv-linker = "1.0.0"
```

Add `crypto-rng`, `crypto-sha256` and/or `crypto-hmac-sha256` to register the
RP2350 TRNG and SHA-256 accelerator as `hasard-crypto` global drivers.
Enable `low-power-idle` to make the thread executor sleep in low-power idle
(`h3.block`/`wfe`, with a per-core wake flag so same-core software wakes are not
missed) instead of the default idle loop (opt-in, default behavior unchanged).
Hardware smoke test: Pico 2 LED heartbeat + SSD1306 tick incremented by timer and
same-core `Signal` wake (also validated with `time-driver-mtime` and with two
thread executors on both cores). Power draw was not measured (no oscilloscope/current probe).

Limitations: thread-executor idle loop only (not `executor-interrupt`); multicore
requires tasks local to each core executor (no cross-core wake into a thread
executor); `time-driver-mtime` is experimental/single-core.

Build for the Hasard target (`riscv32imac-unknown-none-elf`):

```sh
rustup target add riscv32imac-unknown-none-elf
cargo doc --no-default-features --target riscv32imac-unknown-none-elf --features rt,rp235xa,defmt,unstable-pac,time-driver
cargo build --release --target riscv32imac-unknown-none-elf
```

You also need a RISC-V runtime (for example `riscv-rt` 0.18) and a `memory.x` / RP2350 RISC-V boot image definition.
Use [`rp2350-riscv-linker`](https://crates.io/crates/rp2350-riscv-linker) (**version 0.2 or later**, `0.1` is not compatible) for this: it generates `memory.x`
at compile time and adds the `.start_block` image definition needed by `picotool`. It has been tested together with this fork on a Pico 2 in RISC-V mode.
Its README contains a working `.cargo/config.toml`, a complete dependency setup and a flashing script (`picotool uf2 convert ... --family rp2350-riscv`).

```rust
#![no_std]
#![no_main]

use rp2350_riscv_linker as _;
```

For Arm builds, use upstream `embassy-rp`.

On RISC-V, `bind_interrupts!`-style handlers are resolved through a weak-symbol dispatch table: an interrupt with no handler
bound calls a default handler that hangs, so it is noticed. There is no Cortex-M vector table: trap and interrupt dispatch is delegated to the RISC-V runtime.
Add `"-C", "link-arg=-Tembassy_rp_irq.x"` to the target's `rustflags` in `.cargo/config.toml`,
alongside the runtime linker scripts. The HAL supplies this script on the linker search path.

### SHA-256, TRNG and `hasard-crypto`

* Direct HAL driver: `hasard_rp::sha256::Sha256::new(p.SHA256)` then
  `digest(&data) -> [u8; 32]` (one-shot SHA-256 on the RP2350 accelerator).
* TRNG: `hasard_rp::trng::Trng::new_blocking(p.TRNG, Config::default())` with
  `blocking_fill_bytes(buf)`.
* Global `hasard-crypto` drivers: enable `crypto-rng` (TRNG as global RNG),
  `crypto-sha256` (HW SHA-256 as global SHA-256) or `crypto-hmac-sha256`
  (HMAC-SHA-256 on the SHA-256 accelerator).

```rust,ignore
use hasard_crypto::{rng_fill_bytes, HmacSha256, Sha256};

let mut rnd = [0u8; 16];
rng_fill_bytes(&mut rnd);

let digest = Sha256::digest(b"abc");
let mac = HmacSha256::mac(b"key", b"message");
```
* The SHA-256 accelerator is out of reset at boot. Do **not** assert its reset
  from application code while I2C/timer peripherals are active; `hasard-rp`
  0.13.1 no longer touches `RESETS` in the SHA-256 drivers and `reset()` only
  modifies the requested peripheral bits.
* OTP: `hasard_rp::otp::{read_ecc_word, write_ecc_word, read_raw_word,
  write_raw_word}` access OTP rows through the ROM API. Pages 3 through 60 are
  user pages; page 3 is rows `0xC0..0xFF`. Each page can be permanently locked
  through its `PAGEn_LOCK1` row (`0xF80 + 2*n + 1`): the policy byte is repeated
  three times (majority vote) with `LOCK_S` in bits 1:0, `LOCK_NS` in bits 3:2
  and `LOCK_BL` in bits 5:4; `0` is read-write, `1` read-only and `3`
  inaccessible. OTP bits only go from 0 to 1. Enable `unstable-pac` to set the
  runtime `OTP.sw_lock(n)` register as well.

```toml
hasard-rp = { version = "0.13.3", features = [
    "rp235xa", "time-driver", "critical-section-impl", "imagedef-none",
    "crypto-rng", "crypto-sha256", "crypto-hmac-sha256",
] }
hasard-crypto = "0.1.2"
```

### Development

Checks used to validate the crate on the Hasard target:

```sh
# RP2350A
cargo check \
    --target riscv32imac-unknown-none-elf \
    --no-default-features \
    --features "rp235xa rt time-driver"

# RP2350B
cargo check \
    --target riscv32imac-unknown-none-elf \
    --no-default-features \
    --features "rp235xb rt time-driver"

# RP2350A, release profile
cargo check --release \
    --target riscv32imac-unknown-none-elf \
    --no-default-features \
    --features "rp235xa rt time-driver"

# RP2350A, RISC-V machine timer instead of TIMER0
cargo check \
    --target riscv32imac-unknown-none-elf \
    --no-default-features \
    --features "rp235xa rt time-driver-mtime"
```

To make sure no stale `cfg` (for example a leftover Arm or RP2040 one) remains, treat unexpected `cfg` as errors:

```sh
RUSTFLAGS="-D unexpected-cfgs" cargo check \
    --target riscv32imac-unknown-none-elf \
    --no-default-features \
    --features "rp235xb rt time-driver"
```

Building for a non-RISC-V target (or for the RP2040) is rejected on purpose.

### Why the extra `hasard-rp-pac` crate

Upstream `embassy-rp` uses a git revision of `rp-pac` that is newer than the one on crates.io, and crates.io does not accept git dependencies.
To make `hasard-rp` publishable, that revision is packaged as [`hasard-rp-pac`](https://crates.io/crates/hasard-rp-pac)
(Rust library name `hasard_rp_pac`). Its register definitions are unchanged, but Cortex-M dependencies and the interrupt vector table have been removed
(since `rp-pac-riscv` 0.2). It is a dependency of this crate; you do not need to add it yourself.

### Companion Hasard crates

Upstream `embassy-rp` at this commit needs changes from several companion crates, which
are maintained under the `hasard-` prefix. Their library names use underscores
(`hasard_time`, `hasard_executor`, ...). Use **all** of them together in your
application to avoid duplicate or incompatible copies of the same crate:

`hasard-sync`, `hasard-time`, `hasard-time-driver`, `hasard-executor`, `hasard-executor-macros`,
`hasard-embedded-hal`, `hasard-usb-driver`, `hasard-hal-internal`, `hasard-rp-pac`,
`hasard-futures`.

```toml
hasard-time = { version = "0.5" }
hasard-executor = { version = "0.5.1", features = ["platform-riscv32", "executor-thread"] }
hasard-sync = { version = "0.3" }
```

### Status and limitations

* Tested on a real RP2350 running the RISC-V cores. Other peripherals are expected to work as on Arm, but are not all tested.
* RP2040 has no RISC-V cores and is not supported: use upstream `embassy-rp`.
* Cortex-M33 (Arm) mode of the RP2350 is not supported: use upstream `embassy-rp`.
* PSRAM support is not implemented yet.
* The upstream `embassy-crypto-rng` feature was replaced by `crypto-rng`
  (RP2350 TRNG as global `hasard-crypto` RNG) and the `trng` module.
* The `pio_programs::st7789v` driver added in 0.8.0 is experimental and has not been validated on hardware yet.
* 0.8.2 was validated with `cargo check` on `riscv32imac-unknown-none-elf` for both `rp235xa` and `rp235xb` (features `riscv`, `rt`, `time-driver`).
* The Hasard interrupt code was written from the RP2350 datasheet; report odd behaviour in the [issue tracker](https://github.com/jorgeandrecastro/Hasard/issues).

## PIO driver and PIO programs

The PIO driver lives in `hasard_rp::pio`. Since 0.8.0 its source is split into modules,
while every public type is still re-exported from `hasard_rp::pio`:

| Module | Contents |
|---|---|
| `config` | `Config`, `ExecConfig`, `ShiftConfig`, `PinConfig`, `FifoJoin`, `ShiftDirection`, `Direction`, `StatusSource`, `StatusN` |
| `irq` | `InterruptHandler`, `Irq`, `IrqFlags`, `IrqFuture` |
| `fifo` | `StateMachineRx`, `StateMachineTx`, `FifoInFuture`, `FifoOutFuture` |
| `pin` | `Pin`, `PioPin` |
| `state_machine` | `StateMachine` |
| `common` | `Common`, `LoadedProgram`, `InstanceMemory`, `LoadError` |
| `batch` | `PioBatch` |
| `instance` | `Instance` and per-block state |

Ready-made programs are in `hasard_rp::pio_programs` (WS2812, UART, I2S, HD44780, PWM, stepper, ...).
`pio_programs::st7789v` drives ST7789V LCD controllers over a write-only 4-wire SPI generated by a PIO
state machine (SCK and MOSI on PIO, `DC`, `CS` and `RST` on plain GPIOs):

```rust
let Pio { mut common, sm0, .. } = Pio::new(p.PIO0, Irqs);
let prg = PioSt7789vProgram::new(&mut common);
let mut lcd = PioSt7789v::new(
    &mut common, sm0,
    p.PIN_10, p.PIN_11,                          // SCK, MOSI
    Output::new(p.PIN_8, Level::Low),            // DC
    Output::new(p.PIN_9, Level::High),           // CS
    Some(Output::new(p.PIN_12, Level::High)),    // RST
    &prg, DisplayConfig::square_240(), 25_000_000,
);
lcd.init().await;
lcd.fill_screen(0xF800); // RGB565 red
```

## Credits and license

This is Hasard's unofficial, independent RISC-V-first fork of
[`embassy-rp`](https://github.com/embassy-rs/embassy/tree/main/embassy-rp). Credit
for the original HAL work belongs to Embassy and its contributors. The original
MIT OR Apache-2.0 license terms and copyright notices are retained. Hasard is
not affiliated with or endorsed by Embassy.

Thanks to [mschnell1](https://github.com/mschnell1) for the idea of leaving
TIMER0 available to the application by offering a choice of time driver.

## `hasard-time` time driver

Choose at most one HAL time-driver feature:

- `time-driver` uses TIMER0 alarm 0 and its interrupt.
- `time-driver-mtime` uses the RISC-V machine timer (`MTIME` / `MTIMECMP`),
  leaving TIMER0 and its interrupts free. It is experimental and must be used
  from a single core. Its 64-bit compare value needs no re-arming for far-away alarms.

Both use a 1 MHz tick rate. HAL clock initialization starts the RISC-V tick
generator required by the machine timer. Neither time-driver feature is enabled
by default.

Only one global time driver may be registered. Do not combine the HAL's
`time-driver` and `time-driver-mtime` features; enabling both is a compile error.
The `time-driver-mtime` feature enables `hasard-time`'s `driver-riscv` and
initializes it through the HAL. Do not combine `time-driver` with `driver-riscv`,
or either HAL driver with the `std` or `mock-driver` time drivers.

## Embedded-hal

The `hasard-rp` HAL implements the traits from [embedded-hal](https://crates.io/crates/embedded-hal) (v0.2 and 1.0) and [embedded-hal-async](https://crates.io/crates/embedded-hal-async), as well as [embedded-io](https://crates.io/crates/embedded-io) and [embedded-io-async](https://crates.io/crates/embedded-io-async).

## Interoperability

This crate can run on any executor.

Features requiring [`hasard-time`](https://crates.io/crates/hasard-time) need
one global time driver. Select one HAL driver feature above, or provide another
compatible driver in your project.
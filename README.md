# Hazard3

[![Crates.io: hazard3-rp](https://img.shields.io/crates/v/hazard3-rp.svg)](https://crates.io/crates/hazard3-rp)
[![Crates.io: hazard3-esp32-c3-hal](https://img.shields.io/crates/v/hazard3-esp32-c3-hal.svg)](https://crates.io/crates/hazard3-esp32-c3-hal)
[![Crates.io: hazard3-bl61x-pac](https://img.shields.io/crates/v/hazard3-bl61x-pac.svg)](https://crates.io/crates/hazard3-bl61x-pac)
[![Crates.io: hazard3-cli](https://img.shields.io/crates/v/hazard3-cli.svg)](https://crates.io/crates/hazard3-cli)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)

<p align="center">
  <img src="hazard3-cli/templates/esp32-c3/ssd1306/Quirky.jpeg" alt="Quirky, the Hazard3 ecosystem mascot" width="300">
</p>

<p align="center"><b>Quirky</b>, the Hazard3 ecosystem mascot</p>

Hazard3 is an **async embedded Rust ecosystem for RISC-V**: three supported
platforms, a shared crate stack, and `hazard3-cli` to go from `cargo install`
to a flashing, working firmware in one command.

<p align="center"><b>3 platforms · 61 crates on crates.io · 1 CLI · async Rust on RISC-V</b></p>

> **Unofficial, RISC-V-first fork.** Hazard3 is an independent fork of selected
> [Embassy](https://github.com/embassy-rs/embassy) crates,
> maintained by [Jorge Andre Castro](https://github.com/jorgeandrecastro) at
> <https://github.com/jorgeandrecastro/Hazard3>. Its focus is async embedded Rust
> for three RISC-V platforms: RP235x, ESP32-C3 and Bouffalo Lab BL61x, including
> the RP2350 Hazard3 cores. Hazard3 is not affiliated with or endorsed by Embassy.
>
> Published Hazard3 crates use `hazard3-*` package names and `hazard3_*` Rust
> library names. Check crates.io for each package's availability and current version.
> Every release of the former `*-riscv` packages is yanked; existing lockfiles may
> continue to use them, but new dependency resolution should use `hazard3-*`.

## Supported platforms

| Platform | Silicon | Rust support | Status |
|---|---|---|---|
| **RP235x** (Raspberry Pi Pico 2 / Pico 2 W) | RP2350, Hazard3 core (RV32IMAC + bit-manipulation) | [`hazard3-rp`](hazard3-rp/), [`hazard3-rp-pac`](hazard3-rp-pac/) | released 0.9.1, tested on hardware |
| **ESP32-C3** | Espressif ESP32-C3 (RV32IMC) | [`hazard3-esp32-c3-hal`](hazard3-esp32-c3-hal/) | released 0.4.0 |
| **Bouffalo Lab BL61x** | BL616 / BL618, T-Head E907 (RV32IMAFC + DSP, CLIC 64 IRQ) | [`hazard3-bl61x-pac`](hazard3-bl61x-pac/), [`hazard3-bl61x-hal`](hazard3-bl61x-hal/) | released 0.3.0, PAC complete, HAL foundation |

Every platform HAL sits on the same `hazard3-*` core: see
[Ecosystem](#ecosystem). Two of the three platforms are scaffolded by
[`hazard3-cli`](#hazard3-cli-from-zero-to-firmware-in-one-command).

<p align="center">
  <img src="pico2w.jpeg" alt="Raspberry Pi Pico 2 W running Embassy-RISCV" width="420">
</p>

## hazard3-cli: from zero to firmware in one command

[`hazard3-cli`](hazard3-cli/) is the front door of the ecosystem. One command
scaffolds a complete project wired to the current published `hazard3-*`
releases: no copy-pasting dependency versions or linker flags.

```sh
cargo install hazard3-cli

hazard3-cli new my-pico2 --chip pico2 --example quirky
cd my-pico2
./flash.sh
```

Each generated project contains:

- a `Cargo.toml` pinned to the current `hazard3-*` releases from crates.io;
- `.cargo/config.toml` with the right target, linker and runner;
- a working example firmware (Quirky sprite, SSD1306, LD2410C radar, GC9A01 display, …);
- a `flash.sh` where the board needs `picotool`, and a README with wiring.

| `--chip` | `--example` | Rust target |
|---|---|---|
| `esp32-c3` | `ld2410c`, `ssd1306`, `quirky`, `gc9a01` | `riscv32imc-unknown-none-elf` |
| `pico2` | `quirky` | `riscv32imac-unknown-none-elf` |
| `pico2-w` | `quirky`, `quirky-pio` | `riscv32imac-unknown-none-elf` |

```sh
hazard3-cli new my-radar --chip esp32-c3 --example ld2410c  # radar + display
hazard3-cli new my-display --chip esp32-c3 --example gc9a01  # GC9A01 round SPI display
hazard3-cli quirky                                          # mascot in your terminal
```

Full wiring, flashing and example details are in the
[CLI README](hazard3-cli/README.md). BL61x templates are not available yet:
start from the [`hazard3-bl61x-hal` README](hazard3-bl61x-hal/README.md).

## Ecosystem

Everything is published as small, versioned `hazard3-*` crates so you can pull
in exactly what you need: nothing else.

```text
┌────────────────────────────────────────────────────────────────────────────┐
│  TOOLING   hazard3-cli: `cargo install hazard3-cli`                        │
│                                ▼ scaffolds                                 │
┌────────────────────────────────────────────────────────────────────────────┐
│  PLATFORM  hazard3-rp · hazard3-esp32-c3-hal · hazard3-bl61x-pac / -hal    │
│                                   ▼ uses                                   │
┌────────────────────────────────────────────────────────────────────────────┐
│  SERVICES  usb · net-async · cyw43 · crypto · boot · mqtt-lite             │
│                                 ▼ built on                                 │
┌────────────────────────────────────────────────────────────────────────────┐
│  CORE      executor · time · sync · futures · embedded-hal · unitrait      │
└────────────────────────────────────────────────────────────────────────────┘
```

### Platform crates

| Package | Library name | Role |
|---|---|---|
| [`hazard3-rp`](hazard3-rp/) | `hazard3_rp` | RP2350 HAL |
| [`hazard3-rp-pac`](hazard3-rp-pac/) | `hazard3_rp_pac` | RP2350 PAC |
| [`hazard3-esp32-c3-hal`](hazard3-esp32-c3-hal/) | `hazard3_esp32_c3_hal` | ESP32-C3 HAL |
| [`hazard3-bl61x-pac`](hazard3-bl61x-pac/) | `hazard3_bl61x_pac` | Bouffalo Lab BL616/BL618 PAC (0.3.0) |
| [`hazard3-bl61x-hal`](hazard3-bl61x-hal/) | `hazard3_bl61x_hal` | Bouffalo Lab BL616/BL618 HAL foundation (0.3.0) |

### Core and service crates

| Package | Library name | Role |
|---|---|---|
| [`hazard3-net-async`](hazard3-net-async/) | `hazard3_net_async` | Async networking stack |
| [`hazard3-cyw43`](hazard3-cyw43/) | `hazard3_cyw43` | CYW43 WiFi and Bluetooth driver |
| [`hazard3-cyw43-pio`](hazard3-cyw43-pio/) | `hazard3_cyw43_pio` | RP2350 PIO transport for CYW43 |
| [`hazard3-net-driver-channel`](hazard3-net-driver-channel/) | `hazard3_net_driver_channel` | Channel-based network drivers |
| [`hazard3-net`](hazard3-net/) | `hazard3_net` | Xarxa-derived network stack |
| [`hazard3-net-driver`](hazard3-net/hazard3-net-driver/) | `hazard3_net_driver` | Network driver interface |
| `hazard3-executor`, `hazard3-executor-macros`, `hazard3-executor-timer-queue` | `hazard3_executor`, `hazard3_executor_macros`, `hazard3_executor_timer_queue` | Executor |
| `hazard3-time`, `hazard3-time-driver`, `hazard3-time-queue-utils` | `hazard3_time`, `hazard3_time_driver`, `hazard3_time_queue_utils` | Timekeeping |
| `hazard3-sync` | `hazard3_sync` | Synchronization primitives |
| [`hazard3-futures`](hazard3-futures/) | `hazard3_futures` | Future combinators and utilities |
| `hazard3-embedded-hal` | `hazard3_embedded_hal` | `embedded-hal` adapters |
| `hazard3-usb-driver` | `hazard3_usb_driver` | USB driver traits |
| [`hazard3-usb`](hazard3-usb/) | `hazard3_usb` | Async USB device and host stack |
| [`hazard3-usb-dfu`](hazard3-usb-dfu/) | `hazard3_usb_dfu` | USB DFU firmware updates |
| [`hazard3-usb-logger`](hazard3-usb-logger/) | `hazard3_usb_logger` | USB serial logging |
| [`hazard3-usb-synopsys-otg`](hazard3-usb-synopsys-otg/) | `hazard3_usb_synopsys_otg` | Synopsys OTG USB driver |
| [`hazard3-boot`](hazard3-boot/) | `hazard3_boot` | Firmware bootloader and updates |
| [`hazard3-crypto`](hazard3-crypto/) | `hazard3_crypto` | Embedded cryptography API |
| [`hazard3-crypto-rand`](hazard3-crypto-rand/) | `hazard3_crypto_rand` | Operating-system random-number driver |
| [`hazard3-crypto-rustcrypto`](hazard3-crypto-rustcrypto/) | `hazard3_crypto_rustcrypto` | RustCrypto software drivers |
| `hazard3-hal-internal` | `hazard3_hal_internal` | HAL internals |
| `hazard3-unitrait`, `hazard3-unitrait-macros` | `hazard3_unitrait`, `hazard3_unitrait_macros` | Global implementation traits |

For linking and flashing on the Pico 2 in RISC-V mode, use
[`rp2350-riscv-linker`](https://crates.io/crates/rp2350-riscv-linker) 0.2 or later.

### The wider `hazard3-*` namespace

Beyond this repository, the same author publishes the display, sensor and
application crates that the CLI templates use. There are 62 `hazard3-*`
packages in total on crates.io:

- **Displays:** `hazard3-ssd1306` (`-graphics`, `-sprites`, `-3d`, `-physics`),
  `hazard3-st7789v` (`-graphics`, `-plot`, `-sprite`),
  [`hazard3-gc9a01`](https://crates.io/crates/hazard3-gc9a01) 0.4.0
  (GC9A01 round SPI TFT, RGB565, async `no_std`)
- **Sensors:** `hazard3-am2302`, `hazard3-gy-bmi160`, `hazard3-hcsr04`,
  `hazard3-hcsr505`, `hazard3-gl5528`, `hazard3-max4466`, `hazard3-ttp223b`,
  `hazard3-ky023-joystick`, `hazard3-hall-analog`
- **Actuators:** `hazard3-l9110-motor`, `hazard3-piezo`, `hazard3-pwm-buzzer`
- **Comms:** `hazard3-ld2410` (mmWave radar), `hazard3-rp-hc05` (Bluetooth),
  `hazard3-mqtt-lite`
- **Utilities:** `hazard3-async`, `hazard3-mcycle`, `hazard3-watchdog`

## Flagship feature: ESP-NOW

![CYW43-RISC-V ESP-NOW validation](hazard3-cyw43/cyw43-riscv-espnow.png)

[`hazard3-cyw43`](hazard3-cyw43/) and [`hazard3-cyw43-pio`](hazard3-cyw43-pio/) provide the fork's
main hardware feature: bidirectional ESP-NOW communication on the Raspberry Pi
Pico 2 W. The Pico 2 W uses the RP2350 Hazard3 core and the CYW43439 radio
through the RISC-V PIO transport, and communicates with an ESP32-C3 Mini using
PING/PONG action frames.

This ESP-NOW validation is available in `hazard3-cyw43` 0.7.2 and
`hazard3-cyw43-pio` 0.9.1. It was introduced in the former `cyw43-riscv` 0.2.1
and `cyw43-pio-riscv` 0.2.1 packages. It was tested on hardware with sequence-number
validation, PONG matching, timeout detection and round-trip-time measurements.
In the recorded 1,000-exchange benchmark, all exchanges completed successfully
with zero transmission errors, invalid PONGs, unexpected PONGs and timeouts.

## Vision

Hazard3 is a **RISC-V-only** fork covering three platforms: the **RP235x**
(Pico 2 / Pico 2 W), the **ESP32-C3**, and **Bouffalo Lab BL616 / BL618**.
The goal is to make async embedded Rust with Embassy a first-class experience on
RISC-V microcontrollers, starting with the Hazard3 cores of the RP2350.

- **RISC-V only.** This fork does not support Arm Cortex-M or the RP2040
  (which has no RISC-V cores). Some inherited ARM-related metadata and code
  remain in crates awaiting cleanup; they do not imply ARM support. For Arm or
  RP2040, use upstream Embassy.
- **Published on crates.io.** Fork packages use the `hazard3-*` names; upstream
  crates outside this fork's published stack are not being renamed.
- **Consistent names.** Each Rust library uses its `hazard3-*` package name, with
  underscores in Rust imports (for example `hazard3_time`).

Use the `hazard3-*` crates **together** to avoid duplicate or incompatible copies of Embassy
dependencies. Check crates.io for each package's availability.

### Recent releases

The following versions are available on crates.io:

- RP2350: `hazard3-rp` 0.9.1, `hazard3-hal-internal` 0.5.0,
  `hazard3-cyw43` 0.7.2 and `hazard3-cyw43-pio` 0.9.1.
- Core utilities: `hazard3-futures` 0.1.3, `hazard3-embedded-hal` 0.5.2,
  `hazard3-executor` 0.4.2, `hazard3-executor-macros` 0.3.3,
  `hazard3-executor-timer-queue` 0.3.3, `hazard3-sync` 0.3.2,
  `hazard3-time` 0.5.2 and `hazard3-time-queue-utils` 0.3.3.
- Networking: `hazard3-net-async` 0.9.2.
- Boot and crypto: `hazard3-boot` 0.3.2 and `hazard3-crypto`,
  `hazard3-crypto-rand`, `hazard3-crypto-rustcrypto` and
  `hazard3-crypto-test` 0.1.2.
- USB: `hazard3-usb`, `hazard3-usb-dfu`, `hazard3-usb-driver`,
  `hazard3-usb-logger` and `hazard3-usb-synopsys-otg` 0.3.2.
- ESP32-C3: `hazard3-esp32-c3-hal` 0.4.0.
- Displays: `hazard3-gc9a01` 0.4.0.
- CLI: `hazard3-cli` 0.8.0.
- BL61x: `hazard3-bl61x-pac` 0.3.0 and `hazard3-bl61x-hal` 0.3.0.

The `riscv` features were removed from `hazard3-rp` and
`hazard3-hal-internal`; Hazard3 interrupt support is unconditional.
`hazard3-sync` exposes its thread-mode mutex types only with `std`, and
`hazard3-executor-macros` no longer exposes the Cortex-M entry macro.

## Package migration

<details>
<summary>Former <code>*-riscv</code> packages → Hazard3 packages (click to expand)</summary>

| Former package | Hazard3 package |
|---|---|
| `embassy-rp-riscv` | `hazard3-rp` |
| `rp-pac-riscv` | `hazard3-rp-pac` |
| `embassy-net-riscv` | `hazard3-net-async` |
| `xarxa-riscv` | `hazard3-net` |
| `xarxa-driver-riscv` | `hazard3-net-driver` |
| `embassy-net-driver-channel-riscv` | `hazard3-net-driver-channel` |
| `cyw43-riscv` | `hazard3-cyw43` |
| `cyw43-pio-riscv` | `hazard3-cyw43-pio` |
| `embassy-executor-riscv` | `hazard3-executor` |
| `embassy-executor-macros-riscv` | `hazard3-executor-macros` |
| `embassy-executor-timer-queue-riscv` | `hazard3-executor-timer-queue` |
| `embassy-time-riscv` | `hazard3-time` |
| `embassy-time-driver-riscv` | `hazard3-time-driver` |
| `embassy-time-queue-utils-riscv` | `hazard3-time-queue-utils` |
| `embassy-sync-riscv` | `hazard3-sync` |
| `embassy-embedded-hal-riscv` | `hazard3-embedded-hal` |
| `embassy-usb-driver-riscv` | `hazard3-usb-driver` |
| `embassy-usb` | `hazard3-usb` |
| `embassy-usb-dfu` | `hazard3-usb-dfu` |
| `embassy-usb-logger` | `hazard3-usb-logger` |
| `embassy-usb-synopsys-otg` | `hazard3-usb-synopsys-otg` |
| `embassy-boot` | `hazard3-boot` |
| `embassy-crypto` | `hazard3-crypto` |
| `embassy-crypto-rand` | `hazard3-crypto-rand` |
| `embassy-crypto-rustcrypto` | `hazard3-crypto-rustcrypto` |
| `embassy-hal-internal-riscv` | `hazard3-hal-internal` |
| `unitrait-riscv` | `hazard3-unitrait` |
| `unitrait-macros-riscv` | `hazard3-unitrait-macros` |
| `embassy-futures` | `hazard3-futures` |

</details>

The migration updates package names, Rust library names, internal dependencies,
macros and examples to the `hazard3-*` namespace. Replace old dependency keys
and Rust imports, for example `embassy-time` and `embassy_time`, with
`hazard3-time` and `hazard3_time`. This is a source-breaking change; update
feature lists as well as imports. The executor's `embassy-time-driver` feature
is now `hazard3-time-driver`.

`hazard3-futures` is the forked futures crate used by the Hazard3 crates.
`hazard3-time-queue-utils` also uses Hazard3 metadata and provides
`from_hazard3_waker`; its historical ABI symbols are unchanged.

`hazard3-usb` and its DFU, logger, and Synopsys OTG integrations use
Hazard3-namespaced dependencies. The DFU crate uses `hazard3-boot` and
`hazard3-crypto`; none of these packages depend on corresponding `embassy-*`
packages.

## Quick start (RP235x)

Use these compatible dependency versions:

```toml
[dependencies]
hazard3-rp = { version = "0.9.1", features = ["rp235xa", "time-driver", "critical-section-impl", "imagedef-none"] }
hazard3-hal-internal = "0.5"
hazard3-time = "0.5"
hazard3-executor = { version = "0.4", features = ["platform-riscv32", "executor-thread"] }
hazard3-sync = "0.3"
rp2350-riscv-linker = "1.0.0"
```

```sh
rustup target add riscv32imac-unknown-none-elf
cargo build --release --target riscv32imac-unknown-none-elf
```

See the [`hazard3-rp` README](hazard3-rp/README.md) for the full setup.

For the other platforms, start from the platform README:

- ESP32-C3: [`hazard3-esp32-c3-hal` README](hazard3-esp32-c3-hal/README.md)
  (target `riscv32imc-unknown-none-elf`).
- Bouffalo Lab BL61x: [`hazard3-bl61x-hal` README](hazard3-bl61x-hal/README.md) and
  [`hazard3-bl61x-pac` README](hazard3-bl61x-pac/README.md)
  (target `riscv32imafc-unknown-none-elf`).

## RISC-V networking

[`hazard3-net-async`](hazard3-net-async/) brings Embassy networking to this RISC-V ecosystem.
It uses local, versioned network dependencies rather than Git dependencies.

This repository also provides the pinned Xarxa sources needed by `hazard3-net-async`:

- [`hazard3-net`](hazard3-net/): network stack package.
- [`hazard3-net-driver`](hazard3-net/hazard3-net-driver/): driver interface package.

The Rust library names are `hazard3_net_async`, `hazard3_net`, and
`hazard3_net_driver`, respectively.

These networking forks are published under the same repository and are not replacements for upstream
Xarxa or upstream Embassy outside RISC-V projects.

## Tested features

The following configurations and behaviors have been exercised; this is not an
exhaustive peripheral or hardware-support matrix.

- **RP2350 HAL and PAC:** `rp235xa` and `rp235xb` on
  `riscv32imac-unknown-none-elf`, including a release check for `rp235xa`.
  The HAL has also been tested on RP2350 hardware. PSRAM support is not
  implemented.
- **ESP32-C3 HAL:** release builds on `riscv32imc-unknown-none-elf` (see the
  [`hazard3-esp32-c3-hal` README](hazard3-esp32-c3-hal/README.md) for the
  tested examples).
- **GC9A01 display:** `hazard3-gc9a01` 0.4.0, `Spi2`, `gc9a01` HAL example,
  and `hazard3-cli` `esp32-c3` / `gc9a01` template. SPI mode 0, MSB first;
  `CS`, `DC`, `RST`, `SCL`, `SDA`, GND/VCC; no `MISO`, `BL`, or `BLK` if not
  present. `CLK_GATE` is enabled so SPI transfers do not time out. Hardware
  tested; generated `gc9a01` project checked against `hazard3-esp32-c3-hal`
  0.4.0.
- **BL61x PAC:** release builds for `bl616` and `bl618`, with and without `rt`,
  on `riscv32imafc-unknown-none-elf`, plus SVD, memory map and IRQ consistency
  checks and a `riscv-rt` 0.18 link test. DMA (4 channels) and the IR receiver
  are complete; EMAC/AUADC/AUDAC are `bl618`-only. CLIC runtime and hardware
  validation are still to do. The HAL foundation is in place but has no
  peripheral drivers yet.
- **CYW43 and PIO:** bidirectional ESP-NOW PING/PONG communication with an
  ESP32-C3 Mini on Pico 2 W hardware. A 1,000-exchange run completed without
  transmission errors, invalid or unexpected PONGs, or timeouts. CYW43 LED and
  OLED use have also been exercised.
- **Networking:** `hazard3-net-async` with `medium-ethernet,ipv4` has been
  checked. This is not a hardware network integration test.
- **Targeted crate tests:** executor and queue-waker behavior, unitrait/UI,
  time and queues, CYW43, and embedded-HAL checks have been exercised. These
  do not represent a full test matrix for every crate feature or example.

## Contributing

Issues and reports about odd behaviour, in particular on the Hazard3 interrupt code, are welcome in the
[issue tracker](https://github.com/jorgeandrecastro/Hazard3/issues). Changes that reintroduce
Arm or RP2040 support are out of scope for this fork.

## License

The Hazard3 crates forked from Embassy retain the original MIT OR Apache-2.0 license terms and
copyright notices:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

The integrated [`hazard3-net`](hazard3-net/) and [`hazard3-net-driver`](hazard3-net/hazard3-net-driver/)
sources retain the upstream 0-Clause BSD license. The `hazard3-rp-pac` register definitions are generated
from the Pico SDK SVD files and keep their BSD-3-Clause license. The
[`hazard3-bl61x-pac`](hazard3-bl61x-pac/) SVD derives from Bouffalo Lab's
[`bl-pac`](https://github.com/bouffalolab/bl-pac) (Mulan PSL v2) with additions from
the [`bouffalo_sdk`](https://github.com/bouffalolab/bouffalo_sdk) headers (BSD-3-Clause);
see its `NOTICE`.

## Acknowledgements

Hazard3 is an unofficial, independent project with a RISC-V-first philosophy. It is a fork of
selected Embassy crates and includes the Xarxa network stack. Credit for the original work goes
to their respective authors and contributors:

- [Embassy](https://github.com/embassy-rs/embassy)
- [Xarxa](https://github.com/embassy-rs/xarxa)

The original copyright and license notices are preserved in the corresponding directories.
Hazard3 is not affiliated with or endorsed by the Embassy or Xarxa projects

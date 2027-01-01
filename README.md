# Hasard

[![Crates.io: hasard-rp](https://img.shields.io/crates/v/hasard-rp.svg)](https://crates.io/crates/hasard-rp)
[![Crates.io: hasard-esp32-c3-hal](https://img.shields.io/crates/v/hasard-esp32-c3-hal.svg)](https://crates.io/crates/hasard-esp32-c3-hal)
[![Crates.io: hasard-gd32vw553-hal](https://img.shields.io/crates/v/hasard-gd32vw553-hal.svg)](https://crates.io/crates/hasard-gd32vw553-hal)
[![Crates.io: hasard-bl61x-pac](https://img.shields.io/crates/v/hasard-bl61x-pac.svg)](https://crates.io/crates/hasard-bl61x-pac)
[![Crates.io: hasard-ch32](https://img.shields.io/crates/v/hasard-ch32.svg)](https://crates.io/crates/hasard-ch32)
[![Crates.io: hasard-cli](https://img.shields.io/crates/v/hasard-cli.svg)](https://crates.io/crates/hasard-cli)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)

<p align="center">
  <img src="hasard-cli/templates/esp32-c3/ssd1306/Quirky.jpeg"
       alt="Quirky, the Hasard ecosystem mascot"
       width="300">
</p>

<p align="center"><strong>Quirky</strong>, the Hasard ecosystem mascot</p>

Hasard is an embedded Rust ecosystem with a RISC-V-first platform stack,
shared async runtime crates, hardware abstraction layers and project
generation through `hasard-cli`.

It supports five RISC-V targets: RP235x, ESP32-C3, Bouffalo Lab BL61x,
GD32VW553 and WCH CH32. It also includes a standalone, polling ARM Thumb
port for the Beken BK7238; this port is separate from the RISC-V async stack.

> **Unofficial project.** Hasard is an independent fork of selected
> [Embassy](https://github.com/embassy-rs/embassy) crates, maintained by
> [Jorge Andre Castro](https://github.com/jorgeandrecastro).
> It is not affiliated with or endorsed by Embassy.

## Why Hasard

- RISC-V-first support for RP2350 Hasard and three additional RISC-V HAL families.
- Shared `hasard-*` packages for executors, timers, synchronization, futures,
  networking, USB, crypto and embedded-HAL integration.
- Project templates that generate dependencies, targets, linker configuration,
  examples and flashing instructions.
- Hardware validation documented at both ecosystem and crate level.
- Consistent package and Rust import namespaces:
  `hasard-time` / `hasard_time`, `hasard-crypto` / `hasard_crypto`, and so on.

## Supported platforms

| Platform | Target | Main packages | Current status |
|---|---|---|---|
| RP235x: Pico 2 / Pico 2 W | RP2350 Hasard, RV32IMAC with B extension | [`hasard-rp`](hasard-rp/), [`hasard-rp-pac`](hasard-rp-pac/) | HAL 0.15.4 / PAC 0.4.1; hardware-tested (incl. SHA-256, TRNG, crypto, OTP crypto, low-power/dormant) |
| ESP32-C3 | RV32IMC | [`hasard-esp32-c3-hal`](hasard-esp32-c3-hal/) | HAL 0.26.0; GPIO, I2C, UART, SPI, ADC, LEDC, timers, WDT, eFuse and crypto validation |
| Bouffalo Lab BL616 / BL618 | T-Head E907, RV32IMAFC, CLIC | [`hasard-bl61x-pac`](hasard-bl61x-pac/), [`hasard-bl61x-hal`](hasard-bl61x-hal/) | PAC 0.4.0 / HAL 0.26.0; peripherals, CLIC, crypto and SDK/FreeRTOS integrations |
| GD32VW553 | Nuclei N307, RV32IMAFC | [`hasard-gd32vw553-pac`](hasard-gd32vw553-pac/), [`hasard-gd32vw553-hal`](hasard-gd32vw553-hal/) | PAC 0.1.4 / HAL 0.18.1; hardware-tested I2C, UART, GPIO, SPI/DMA, timers, ADC and TRNG |
| WCH CH32V203C8T6 | QingKe V4B, RV32IMAC | [`hasard-ch32`](hasard-ch32/) | HAL 0.21.0; I2C, UART, EXTI, ADC, SPI/DMA, CRC, watchdog, timer capture and PWM |
| BK7238 | ARMv5TE Thumb | [`hasard-bk7238-pac`](hasard-bk7238-pac/), [`hasard-bk7238-hal`](hasard-bk7238-hal/) | PAC 0.1.0 / HAL 0.5.0; standalone port (GPIO/I2C2/UART1-2, TIMER0 time driver, shared TIMER1/TIMER2 IRQ + async wake, PWM bring-up) hardware-tested on NiceMCU XH-WB3S |

## Quick start

Install the project generator:

```sh
cargo install hasard-cli
```

Create and build a project:

```sh
hasard-cli new my-firmware --chip pico2 --example quirky
cd my-firmware
./flash.sh
```

Replace `pico2` and `quirky` with any supported chip/example combination.

```sh
hasard-cli new --help
```

### Platform entry points

- Pico 2 / Pico 2 W: [`hasard-rp`](hasard-rp/README.md)
- ESP32-C3: [`hasard-esp32-c3-hal`](hasard-esp32-c3-hal/README.md)
- BL616 / BL618:
  [`hasard-bl61x-hal`](hasard-bl61x-hal/README.md) and
  [`hasard-bl61x-pac`](hasard-bl61x-pac/README.md)
- GD32VW553:
  [`hasard-gd32vw553-hal`](hasard-gd32vw553-hal/README.md) and
  [`hasard-gd32vw553-pac`](hasard-gd32vw553-pac/README.md)
- CH32V203C8T6: [`hasard-ch32`](hasard-ch32/README.md)
- BK7238: [`hasard-bk7238-hal`](hasard-bk7238-hal/README.md)

### Recent changes

- BK7238 (`hasard-bk7238-hal` 0.5.0): shared TIMER1/TIMER2 IRQ dispatcher, real
  `schedule_wake` (TIMER2 one-shot), PWM group bring-up (P6-P9 mapping validated
  on XH-WB3S), new `pwm_oled` example; CLI templates `bk7238/async-tick` and
  `bk7238/pwm-oled` (CLI 0.128.0).
- `hasard-executor` no-atomic BK7238 port is **experimental/local only** (not
  published): spawn/poll works on thumbv5te, but timer-wake integration is not
  validated; keep BK7238 on the `block_on` + time-driver/IRQ pattern for now.

## `hasard-cli` templates

The CLI is the fastest way to obtain a complete, target-specific project:

| Chip | Available example families |
|---|---|
| `esp32-c3` | displays, LD2410C radar, ADC1, LEDC PWM, GPIO IRQ, temperature, RNG, timer, SHA-256 and native RTOS smoke |
| `bl616` | displays, radar, GPIO/PWM/ADC, TRNG, SHA-256, AES-128, combined crypto, FreeRTOS, native RTOS smoke/sync/crypto/async-timer/executor and WiFi SDK paths |
| `gd32vw553` | displays, async I/O, DMA, PWM, watchdog, ADC, timer capture, TRNG and native RTOS smoke |
| `pico2` | Quirky SSD1306, SHA-256/TRNG/RNG/HMAC/crypto/OTP, low-power idle, multicore low-power, POWMAN dormant deep-sleep (alarm/GPIO/resume POC), PIO UART and native RTOS smoke |
| `pico2-w` | Quirky, CYW43 PIO and ESP-NOW examples |
| `bk7238` | Quirky SSD1306 and TIMER1 IRQ tick examples |
| `ch32v203c8t6` | I2C and UART IRQ/DMA, displays, sensors, ADC, SPI, PWM, watchdog, CRC and timer capture |

Full combinations and flashing instructions are maintained in the
[`hasard-cli` README](hasard-cli/README.md).

Generated projects include:

- pinned `hasard-*` dependencies;
- the correct Rust target and linker configuration;
- a working firmware example;
- wiring or pin notes;
- a flash script when the board/toolchain supports it.

## Platform notes

### RP235x (Pico 2 / Pico 2 W)

`hasard-rp` 0.15.4 provides blocking and async peripheral drivers, PIO, DMA,
USB, multicore and CYW43 integration. RP2350-specific additions include
opt-in `low-power-idle` (Hazard3 `wfe`/`sev` thread-executor idle, same-core
wake-safe) and opt-in `dormant` POWMAN deep sleep (reboot-on-wake; alarm/GPIO
wake; retained scratch resume POC). Dormant is experimental and not
power-measured; no CPU/peripheral context resume.

See [`hasard-rp/README.md`](hasard-rp/README.md) and
[`hasard-rp/CHANGELOG.md`](hasard-rp/CHANGELOG.md).

### ESP32-C3

The HAL 0.26.0 is the current ESP32-C3 package. It provides GPIO, I2C, UART,
SPI, ADC1, LEDC PWM, SYSTIMER, MWDT, eFuse read-only access and hardware crypto.

Hardware-validated features include ADC1 blocking/IRQ reads, LEDC fade,
GPIO9 button IRQ, UART/I2C/SPI paths, temperature, RNG, SHA-256 and
AES/HMAC/RSA crypto accelerators.

See [`hasard-esp32-c3-hal/CHANGELOG.md`](hasard-esp32-c3-hal/CHANGELOG.md)
for the per-release feature history.

### BL616 / BL618

`hasard-bl61x-hal` 0.26.0 provides BL616 and BL618 PAC integration and
BL616 peripheral drivers including I2C0, UART0, SPI/SoftSpi, GPIO, PWM, ADC,
WDT, DMA, delay, TRNG and SEC_ENG crypto.

BL618 support is provided by the PAC and selected peripheral/runtime code;
BL618 I2C0 is not implemented in the HAL.

The HAL supports:

- blocking and async embedded-HAL I2C/UART paths;
- CLIC-backed interrupt paths behind explicit features;
- TIMER0 as an interrupt-driven time source;
- SEC_ENG SHA-1/224/256/384/512/512-224/512-256;
- HMAC-SHA1/224/256/384/512/512-224/512-256;
- AES-128/256 ECB/CBC/CTR/GCM and GMAC/GHASH primitives.

Crypto limitations are intentional and documented in the HAL:

- crypto is blocking;
- GPADC is blocking one-shot only; async/DMA IRQ ADC support is not available;
- AES-GCM uses a 96-bit nonce;
- AES-GCM AAD and data lengths require 16-byte alignment;
- PKA/ECC/RSA is not exposed as a supported API;
- AES-192 is not implemented;
- no secure-boot or OTP-key helper is included.

### BL616 FreeRTOS and WiFi

Two distinct runtime approaches are available:

- **SDK FreeRTOS/lwIP:** `wifi-sdk-rust`, `rtos-ssd1306-counter` and related
  templates run in the Bouffalo SDK environment. FreeRTOS owns scheduling and
  WiFi/lwIP integration.
- **Native `hasard-rtos`:** a no-std scheduler for non-SDK applications.
  It is currently a 0.4.1 WIP.

The native RTOS is hardware-smoke-tested on BL616DK, but WiFi is not yet
supported by that path. Native RTOS has a fixed task set and stack allocation,
exclusive CLIC/TIMER0 ownership, and must not run together with HAL
`time-driver`, `i2c-irq` or another `_clic` runtime.

The CLI includes dedicated native RTOS templates:

- `rtos-hasard-smoke`: preemption, OLED/LED and monotonic time;
- `rtos-sync-crypto`: `hasard-sync::Signal`/`Mutex` plus SEC_ENG TRNG/SHA-256;
- `rtos-async-timer`: `hasard-time::Timer::after_millis().await` in an RTOS task;
- `rtos-executor`: `hasard-executor` and async timers running inside RTOS tasks.

Use the SDK/FreeRTOS path for WiFi. Use native RTOS only for workloads that
do not require proprietary RF/PHY/MAC bring-up.

### GD32VW553

HAL 0.18.1 provides I2C, UART, GPIO, SPI, DMA, PWM, delay, watchdog, ADC,
timer input capture and hardware TRNG. The ECLIC runtime, SysTimer time
driver and N307 executor integration are available behind the matching features.

The hardware validation status is maintained in the
[`hasard-gd32vw553-hal` README](hasard-gd32vw553-hal/README.md).
The chip's WiFi/BLE radio is not implemented in the HAL.

### CH32V203C8T6

`hasard-ch32` 0.21.0 provides blocking and interrupt-backed I2C, UART, EXTI,
ADC and SPI drivers, DMA, CRC, IWDG and timer PWM/input capture.

Hardware-tested paths include I2C with SSD1306, UART/LD2410C reception,
EXTI buttons, ADC, SPI loopback and GC9A01 displays, PWM, DMA and watchdog
reset behavior. USART1 has no receive FIFO; applications at high baud rates
must drain incoming data promptly.

### BK7238

The BK7238 port is a separate classic ARM Thumb implementation, not a RISC-V
port. It provides the SDK-derived PAC, boot runtime, polling GPIO/I2C2/UART,
TIMER0 tick handling, watchdog refresh and a minimal ICU IRQ dispatcher.

The `bk7238` / `quirky` (SSD1306) and `bk7238` / `irq-tick` (TIMER1 1 Hz
interrupt with OLED heartbeat/tick) templates have been hardware-tested on
NiceMCU XH-WB3S. The port does not provide executor integration or support for
the WiFi/BLE libraries; IRQ support is limited to lines 0..=15 with one
handler per line and FIQ kept masked. See
[`hasard-bk7238-hal`](hasard-bk7238-hal/README.md) for the complete bring-up
and flashing procedure.

## Ecosystem

### Platform crates

| Package | Role |
|---|---|
| [`hasard-rp`](hasard-rp/) | RP2350 HAL |
| [`hasard-rp-pac`](hasard-rp-pac/) | RP2350 PAC |
| [`hasard-esp32-c3-hal`](hasard-esp32-c3-hal/) | ESP32-C3 HAL |
| [`hasard-bl61x-pac`](hasard-bl61x-pac/) | BL616/BL618 PAC |
| [`hasard-bl61x-hal`](hasard-bl61x-hal/) | BL616/BL618 HAL |
| [`hasard-gd32vw553-pac`](hasard-gd32vw553-pac/) | GD32VW553 PAC |
| [`hasard-gd32vw553-hal`](hasard-gd32vw553-hal/) | GD32VW553 HAL |
| [`hasard-ch32`](hasard-ch32/) | CH32V203C8T6 HAL |
| [`hasard-bk7238-pac`](hasard-bk7238-pac/) | BK7238 PAC |
| [`hasard-bk7238-hal`](hasard-bk7238-hal/) | Standalone BK7238 polling + IRQ HAL |

### Runtime and service crates

- **Execution and time:** `hasard-executor`, `hasard-executor-macros`,
  `hasard-executor-timer-queue`, `hasard-time`, `hasard-time-driver`,
  `hasard-time-queue-utils`
- **Concurrency:** `hasard-sync`, `hasard-futures`, `hasard-unitrait`
- **HAL adapters:** `hasard-embedded-hal`, `hasard-hal-internal`
- **Networking:** `hasard-net-async`, `hasard-net`, `hasard-net-driver`,
  `hasard-net-driver-channel`
- **Radio:** `hasard-cyw43`, `hasard-cyw43-pio`
- **Crypto:** `hasard-crypto`, `hasard-crypto-rand`,
  `hasard-crypto-rustcrypto`, `hasard-crypto-test`
- **Boot and USB:** `hasard-boot`, `hasard-usb`, `hasard-usb-dfu`,
  `hasard-usb-driver`, `hasard-usb-logger`, `hasard-usb-synopsys-otg`
- **Native RTOS:** [`hasard-rtos`](hasard-rtos/) 0.4.2 (WIP,
  smoke HW-validated on BL61x/ESP32-C3/GD32VW55x/RP2350 Hasard)

Use compatible `hasard-*` crates together to avoid duplicate or incompatible
versions of the shared dependencies.

## Published versions

The versions below reflect the checked-in package manifests and local release
state on 2027-01-01. Crates are versioned independently.

| Area | Packages |
|---|---|
| Platforms | `hasard-rp` 0.15.4, `hasard-rp-pac` 0.4.1; `hasard-esp32-c3-hal` 0.26.0; `hasard-bl61x-pac` 0.4.0, `hasard-bl61x-hal` 0.26.0; `hasard-gd32vw553-pac` 0.1.4, `hasard-gd32vw553-hal` 0.18.1; `hasard-ch32` 0.21.0 |
| CLI | `hasard-cli` 0.125.0 |
| BK7238 | `hasard-bk7238-pac` 0.1.0, `hasard-bk7238-hal` 0.5.0 |
| Core | `hasard-executor` 0.6.0, `hasard-time` 0.5.3, `hasard-sync` 0.3.2, `hasard-futures` 0.1.3 |
| RTOS | `hasard-rtos` 0.4.2 |
| Radio/network/crypto | `hasard-cyw43` 0.8.0, `hasard-cyw43-pio` 0.10.2, `hasard-net-async` 0.9.3, `hasard-crypto` 0.1.2 |

For setup or feature requirements, use the versioned crate README rather than
assuming that every HAL exposes the same feature set.

## ESP-NOW flagship

`hasard-cyw43` and `hasard-cyw43-pio` provide RISC-V PIO transport and
bidirectional ESP-NOW communication on Pico 2 W.

![CYW43-RISC-V ESP-NOW validation](hasard-cyw43/cyw43-riscv-espnow.png)

Hardware validation uses PING/PONG frames between a Pico 2 W/RP2350 Hasard
and an ESP32-C3 Mini. A 1,000-exchange benchmark completed without transmission
errors, invalid PONGs, unexpected PONGs or timeouts.

## Native RTOS status

`hasard-rtos` 0.4.2 is a native no-std RTOS implementation with ports for
BL616/BL618, ESP32-C3, GD32VW553 and RP2350 Hasard.
The implementation includes:

- preemptive TIMER0/CLIC tick;
- priority scheduling and round-robin behavior;
- cooperative yields and sleep APIs;
- full GPR/FPU context switching;
- static task stacks and stack canaries;
- `Mutex`, signals, notifications and monotonic time features.
- optional `sync` and `time` integrations;
- a tick-hz-100 time driver for `hasard-time::Timer::after_*().await`,
  with timer wakes drained on RTOS ticks.

Hardware smoke tests have been performed on BL616DK, ESP32-C3, GD32VW553 and
Pico 2/RP2350 Hasard, including OLED/LED, GPIO, preemption, synchronization,
TRNG/SHA-256 and async timer integration where applicable. The crate remains
WIP and not production-ready. WiFi is not supported by native RTOS yet.

The SDK-backed FreeRTOS path remains the supported option for WiFi and SDK
platform integration.

## Package migration

<details>
<summary>Former <code>*-riscv</code> packages to Hasard names</summary>

| Former package | Hasard package |
|---|---|
| `embassy-rp-riscv` | `hasard-rp` |
| `rp-pac-riscv` | `hasard-rp-pac` |
| `embassy-net-riscv` | `hasard-net-async` |
| `xarxa-riscv` | `hasard-net` |
| `xarxa-driver-riscv` | `hasard-net-driver` |
| `embassy-net-driver-channel-riscv` | `hasard-net-driver-channel` |
| `cyw43-riscv` | `hasard-cyw43` |
| `cyw43-pio-riscv` | `hasard-cyw43-pio` |
| `embassy-executor-riscv` | `hasard-executor` |
| `embassy-executor-macros-riscv` | `hasard-executor-macros` |
| `embassy-executor-timer-queue-riscv` | `hasard-executor-timer-queue` |
| `embassy-time-riscv` | `hasard-time` |
| `embassy-time-driver-riscv` | `hasard-time-driver` |
| `embassy-time-queue-utils-riscv` | `hasard-time-queue-utils` |
| `embassy-sync-riscv` | `hasard-sync` |
| `embassy-embedded-hal-riscv` | `hasard-embedded-hal` |
| `embassy-usb-driver-riscv` | `hasard-usb-driver` |
| `embassy-usb` | `hasard-usb` |
| `embassy-usb-dfu` | `hasard-usb-dfu` |
| `embassy-usb-logger` | `hasard-usb-logger` |
| `embassy-usb-synopsys-otg` | `hasard-usb-synopsys-otg` |
| `embassy-boot` | `hasard-boot` |
| `embassy-crypto` | `hasard-crypto` |
| `embassy-crypto-rand` | `hasard-crypto-rand` |
| `embassy-crypto-rustcrypto` | `hasard-crypto-rustcrypto` |
| `embassy-hal-internal-riscv` | `hasard-hal-internal` |
| `unitrait-riscv` | `hasard-unitrait` |
| `unitrait-macros-riscv` | `hasard-unitrait-macros` |
| `embassy-futures-riscv` | `hasard-futures` |

</details>

Migration requires updating package names, Rust imports, features and
internal dependencies. For example:

```toml
embassy-time = "0.5" # old
hasard-time = "0.5"  # Hasard
```

```rust
use embassy_time::Timer; // old
use hasard_time::Timer;  // Hasard
```

Existing former `*-riscv` releases are yanked. New dependency resolution should
use the `hasard-*` namespace.

## Networking

`hasard-net-async` provides Embassy-compatible networking using local,
versioned network dependencies. The repository also pins the source crates
needed for `hasard-net`, `hasard-net-driver` and
`hasard-net-driver-channel`.

These networking crates are Hasard/Xarxa forks for RISC-V and are not
replacements for upstream Xarxa or upstream Embassy outside RISC-V projects.

## Validation scope

The repository has different confidence levels by subsystem:

- **Hardware-validated:** platform-specific examples and driver paths described
  in the linked HAL/CLI READMEs.
- **Build-validated:** target and feature combinations compiled by the
  repository and release tooling.
- **WIP:** native RTOS, SDK WiFi bridges and proprietary platform integration
  where explicitly marked.

The tables and summaries above are not a promise that every feature has been
tested together on every board. Always read the linked crate README and
changelog before selecting experimental features.

## Contributing

Reports about interrupt code, context switching and hardware edge cases are
welcome in the
[issue tracker](https://github.com/jorgeandrecastro/Hasard/issues).

Changes that add Cortex-M or RP2040 support are outside the RISC-V-first scope
of this fork. The BK7238 exception is ARM Thumb/polling and does not change
that policy.

## License

- MIT ([LICENSE-MIT](LICENSE-MIT))
- Apache License 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- CC BY-SA 4.0 for project documentation ([LICENSE-CC-BY-SA](LICENSE-CC-BY-SA))

Repository-wide documentation updates are recorded in
[CHANGELOG.md](CHANGELOG.md).

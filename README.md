# Hasard

[![Crates.io: hasard-rp](https://img.shields.io/crates/v/hasard-rp.svg)](https://crates.io/crates/hasard-rp)
[![Crates.io: hasard-esp32-c3-hal](https://img.shields.io/crates/v/hasard-esp32-c3-hal.svg)](https://crates.io/crates/hasard-esp32-c3-hal)
[![Crates.io: hasard-gd32vw553-hal](https://img.shields.io/crates/v/hasard-gd32vw553-hal.svg)](https://crates.io/crates/hasard-gd32vw553-hal)
[![Crates.io: hasard-bl61x-pac](https://img.shields.io/crates/v/hasard-bl61x-pac.svg)](https://crates.io/crates/hasard-bl61x-pac)
[![Crates.io: hasard-ch32](https://img.shields.io/crates/v/hasard-ch32.svg)](https://crates.io/crates/hasard-ch32)
[![Crates.io: hasard-cli](https://img.shields.io/crates/v/hasard-cli.svg)](https://crates.io/crates/hasard-cli)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)

<p align="center">
  <img src="hasard-cli/templates/esp32-c3/ssd1306/Quirky.jpeg" alt="Quirky, the Hasard ecosystem mascot" width="300">
</p>

<p align="center"><b>Quirky</b>, the Hasard ecosystem mascot</p>

Hasard is an **async embedded Rust ecosystem for RISC-V**: five RISC-V
platforms, a shared crate stack, and `hasard-cli` to go from `cargo install`
to a flashing, working firmware in one command. It also includes a
standalone polling ARM Thumb port for the Beken BK7238 (`hasard-bk7238-pac`
and `hasard-bk7238-hal`), documented separately below.

## Renaming of the ecosystem

As of 2026-12-09, the ecosystem is renamed from **Hazard3** to **Hasard**.
The new package names use `hasard-*`, Rust library names use `hasard_*`,
and crate directories use the same `hasard-*` spelling. Existing crate versions
are kept unchanged. Update lockfiles and dependency declarations explicitly
from `hazard3-*` / `hazard3_*` to `hasard-*` / `hasard_*`.

This migration avoids confusion with Raspberry Pi teams and their projects,
and prevents the project name from needing repeated explanation. It is being
performed before the old name becomes widespread; delaying it would add
technical and ecosystem migration debt.

<p align="center"><b>5 RISC-V platforms + standalone BK7238 port · 1 CLI · async Rust on RISC-V</b></p>

> **Unofficial, RISC-V-first fork.** Hasard is an independent fork of selected
> [Embassy](https://github.com/embassy-rs/embassy) crates,
> maintained by [Jorge Andre Castro](https://github.com/jorgeandrecastro) at
> <https://github.com/jorgeandrecastro/Hasard>. Its focus is async embedded Rust
> for five RISC-V platforms: RP235x, ESP32-C3, Bouffalo Lab BL61x,
> GigaDevice GD32VW553 and WCH CH32, including the RP2350 Hazard3 cores.
> The standalone Beken BK7238 port is a polling ARM Thumb HAL outside the
> RISC-V async stack.
> Hasard is not affiliated with or endorsed by Embassy.
>
> Published Hasard crates use `hasard-*` package names and `hasard_*` Rust
> library names. Check crates.io for each package's availability and current version.
> Every release of the former `*-riscv` packages is yanked; existing lockfiles may
> continue to use them, but new dependency resolution should use `hasard-*`.

## Supported platforms

| Platform | Silicon | Rust support | Status |
|---|---|---|---|
| **RP235x** (Raspberry Pi Pico 2 / Pico 2 W) | RP2350, Hazard3 core (RV32IMAC + bit-manipulation) | [`hasard-rp`](hasard-rp/), [`hasard-rp-pac`](hasard-rp-pac/) | HAL 0.9.4, PAC 0.4.1; tested on hardware |
| **ESP32-C3** | Espressif ESP32-C3 (RV32IMC) | [`hasard-esp32-c3-hal`](hasard-esp32-c3-hal/) | HAL 0.24.0; GPIO/I2C/UART/SPI/ADC/LEDC PWM/SYSTIMER/WDT/eFuse, IRQ async paths and hardware validation |
| **Bouffalo Lab BL61x** | BL616 / BL618, T-Head E907 (RV32IMAFC + DSP, CLIC 64 IRQ) | [`hasard-bl61x-pac`](hasard-bl61x-pac/), [`hasard-bl61x-hal`](hasard-bl61x-hal/) | PAC 0.4.0, HAL 0.26.0; I2C0/UART0/SPI/SoftSpi/GPIO/PWM/ADC/WDT/DMA/TRNG/SHA/AES/GMAC/GCM/`hasard-crypto` drivers, CLIC IRQ + TIMER0 time driver, validated on BL616DK; WiFi and FreeRTOS SDK paths available |
| **GigaDevice GD32VW553** | GD32VW553K/H, Nuclei N307 (RV32IMAFC) | [`hasard-gd32vw553-pac`](hasard-gd32vw553-pac/), [`hasard-gd32vw553-hal`](hasard-gd32vw553-hal/) | PAC 0.1.3, HAL 0.17.0; I2C/GPIO/UART/SPI/DMA/PWM/watchdog/ADC/timer capture/TRNG |
| **WCH CH32** | CH32V203C8T6, QingKe V4B (RV32IMAC) | [`hasard-ch32`](hasard-ch32/) | HAL 0.20.0; I2C/UART/EXTI/ADC/SPI/DMA/CRC/IWDG/timer capture with PFIC IRQ paths validated on hardware, plus PWM |
| **Beken BK7238** (standalone ARM Thumb polling port, not RISC-V) | BK7238, ARMv5TE Thumb, NiceMCU XH-WB3S | [`hasard-bk7238-pac`](hasard-bk7238-pac/), [`hasard-bk7238-hal`](hasard-bk7238-hal/) | PAC 0.1.0, HAL 0.1.0; boot runtime, GPIO, polling I2C2, UART1/UART2, 64-bit TIMER0 time driver and watchdog refresh; `quirky` SSD1306 example validated on XH-WB3S |

### BK7238 standalone port

- `hasard-bk7238-pac` 0.1.0 is the SDK-derived PAC (register definitions only);
  `hasard-bk7238-hal` 0.1.0 adds the classic Thumb boot runtime (`bk7238.x`),
  polling GPIO/I2C2/UART drivers, a 64-bit monotonic TIMER0 microsecond clock
  and `wdt::feed` for the watchdog left running by the stock bootloader.
- The `hasard-cli` `bk7238` / `quirky` template builds for the Tier-3
  `thumbv5te-none-eabi` target with nightly Rust + `-Z build-std=core`, packs
  with `ltchiptool elf2bin xh-wb3s` (keep ELF symbols: `strip = false`) and
  flashes the app image at `0x11000` over UART1 (P11/P10). Hardware-validated
  on NiceMCU XH-WB3S: OLED on P24/P26, UART2 logs on P0/P1, LED on P6, 1 s
  TIMER0 refresh, watchdog feeding, no reset past the watchdog period.
- Polling only (no IRQ/executor integration); Wi-Fi/BLE radio libraries and
  `hasard-executor` integration are not supported. See the
  [`hasard-bk7238-hal` README](hasard-bk7238-hal/README.md) for bring-up
  fixes, pin muxing, backup/flash procedure and limitations.
- `hasard-bk7238-pac` 0.1.0, `hasard-bk7238-hal` 0.1.0 and
  `hasard-cli` 0.105.0 are the currently documented published versions.

### GD32VW553 status

HAL 0.17.0 provides blocking/async I2C, blocking/async UART, GPIO output/input,
SPI0, DMA, timer PWM/delay, FWDGT watchdog, ADC and timer input capture. It also
adds the hardware TRNG driver. ECLIC interrupt support, the SysTimer time
driver and the N307 executor integration are available.

The CLI `gd32vw553` / `quirky` template was tested on a
GD32VW553-IOT-V2 style board with an SSD1306 on I2C0 (PA2 SCL, PA3 SDA,
address `0x3C`); the async I2C/UART/GPIO, ST7789V SPI/DMA, PWM, watchdog,
ADC, timer capture and TRNG paths are covered by matching hardware-tested CLI
templates. The chip's Wi-Fi/BLE radio is not yet supported by the HAL.

### ESP32-C3 hardware additions

- HAL 0.15.0–0.24.0 adds hardware crypto and platform facilities: RNG,
  AES-128/256 ECB/CBC/CTR/GCM/CCM/CMAC, HMAC-SHA1/224/256, SHA-1/224/256,
  eFuse-backed HMAC-SHA256 and RSA modular exponentiation. The shared
  `crypto` feature registers the available `hasard-crypto` drivers.
- HAL 0.24.0 adds read-only eFuse access, WDT refresh/reset support and
  SYSTIMER counter reads, keeping the CLI ESP32-C3 templates on the latest HAL.
- HAL 0.5.0 adds ADC1 blocking and IRQ-driven one-shot reads on GPIO0-GPIO5,
  plus interrupt-driven `SPI2` async transfers. ADC1 and SPI loopback paths
  have been hardware-validated.
- HAL 0.6.0 adds LEDC low-speed PWM: six channels, four timers and 1-14 bit
  duty, with the `pwm-led-fade` template fading GPIO8 on hardware.
- HAL 0.7.0 adds `gpio::Input` with rising, falling, any-edge and level waits
  through the `GPIO` interrupt. The `gpio-irq-button` template validates the
  BOOT button on GPIO9.

### BL61x crypto and hardware RNG

- HAL 0.15.0 adds a blocking SEC_ENG TRNG with health-test error handling and
  an optional `crypto-rng` backend for `hasard-crypto`.
- HAL 0.16.0–0.18.0 add SHA-256/SHA-1/224/256/384/512/512T support and
  hardware `hasard-crypto` driver registrations. SHA vectors are validated on
  BL616DK.
- HAL 0.17.0–0.26.0 add AES-128/AES-256 ECB/CBC/CTR, GMAC/GHASH, AES-GCM,
  HMAC-SHA1/224/256/384/512/512-224/512-256 and the remaining `hasard-crypto`
  driver registrations. NIST SHA/AES/GCM and HMAC vectors are validated on BL616DK.
- The CLI provides `bl616` / `trng`, `sha256`, `aes128` and `crypto` templates.
  The `crypto` template combines SHA-256, AES-128-GCM and TRNG on an SSD1306.
  Templates are pinned to `hasard-bl61x-hal` 0.26.0 and are flashed through
  the Bouffalo Lab SDK `flash.sh`.
- The BL616 crypto APIs are blocking. PKA/ECC/RSA is not exposed as a supported
  API, AES-192 is not implemented, and AES-GCM is limited to 96-bit IVs and
  16-byte-aligned AAD/plaintext/ciphertext lengths. No secure-boot or OTP-key
  helper is part of the current HAL.

### Native RTOS (experimental)

[`hasard-rtos`](hasard-rtos/) is a native no-std BL61x RTOS experiment for
T-Head E907, RV32IMAFC and CLIC. Version 0.0.1 currently provides static task
slots, 4 KiB stacks, voluntary yield and UART debug traces. It is not
published and has not been hardware-validated. The published `bl616`
`rtos-ssd1306-counter` and `wifi-sdk-rust` templates use the separate
Bouffalo SDK FreeRTOS/FFI path instead.

### BL61x WiFi v1 (validated)

- `hasard-cli` `bl616` / `wifi-sdk-rust` generates a 1-card + 1-SSD1306 project (SCL=GPIO14 SDA=GPIO11, like quirky). Status is shown on the OLED.
- Architecture: Bouffalo SDK FreeRTOS/lwIP is the sole scheduler; Rust app is compiled as `staticlib` and linked into the SDK `wifi_sta` app as a FreeRTOS task. No `hasard-executor`/smoltcp in this path.
- Build requires `BL_SDK_BASE`, RISC-V GCC toolchain, and `WIFI_SSID`/`WIFI_PASS` (or `ssid`/`pass`) at build time; flash with `COMX=/dev/ttyUSB0 ./build.sh flash` (BOOT held at reset, then normal reset).
- Hardware-validated on BL616: STA connect + `GOT_IP` + Rust task alive on OLED.

### BL61x I2C validation

- PAC 0.4.0 (breaking) fixes the BL616 I2C `config` layout from the Bouffalo
  SDK: 10-bit slave address at 8:17, packet length at 20:27. PAC 0.3.0 used
  the BL602/BL702 layout (7-bit address at 8:14, packet length at 16:23), so
  every I2C packet was programmed with the wrong address/length and an
  SSD1306 stayed black.
- HAL `I2C0` (blocking/async, GPIO14 SCL, GPIO11 SDA) was validated on a
  BL616DK board with an SSD1306 at `0x3C` through the `hasard-cli` `bl616` /
  `quirky` template and its Bouffalo SDK `flash.sh` (Quirky / `Hello
  Hasard!!` / inverted Quirky rotation with a counter refreshed every
  200 ms).
- HAL 0.6.0 adds the opt-in `i2c-irq` feature: a minimal CLIC runtime in the
  HAL (CLIC setup, trap entry and dispatch) that parks async I2C waits on
  the interrupt instead of busy-polling. HAL 0.7.0 generalizes it into a
  table-driven `bind` API for any CLIC line and adds the reusable
  `time-driver` `Timer0Driver` (TIMER0 compare `schedule_wake`) — the
  foundation for interrupt-driven work later (background computation,
  WiFi, …).
- HAL 0.8.0 completes the interrupt path on hardware: `hasard-executor`
  0.5.0 adds a dedicated `platform-riscv32-e907` idle (interrupts-enabled
  `wfi`, since the generic section-guarded idle does not wake for pending
  CLIC interrupts on E907), and the HAL's CLIC runtime mirrors the SDK core
  setup (CLIC-mode `mtvec` with its own aligned trap entry, `MTVT`, T-Head
  `MXSTATUS`/`MEXSTATUS`, `mstatus.FS`). The BL616 `quirky` template now
  runs the OLED as an executor task with `i2c-irq` and the TIMER0 CLIC
  time driver, validated on the BL616DK + SSD1306. The CORET systimer
  compare is deliberately not used for wakes: on BL616 its trap (CLIC
  line 7) never returns control to the main context, while the TIMER0
  compare (line 52) follows the regular peripheral CLIC path. The
  compare handler re-arms a short TIMER0 backup after each wake, closing
  the wake/`wfi` race.

### CH32V203C8T6 hardware validation

`hasard-ch32` 0.20.0 provides blocking and async I2C, USART1, ADC1 and SPI
drivers, async EXTI GPIO, hardware CRC, and hardware PWM on TIM1–TIM4. The following
interrupt-driven paths have been validated on a CH32V203C8T6: I2C with an
SSD1306, USART1 with an LD2410C radar, EXTI button input, ADC1 with a
potentiometer, and SPI1 loopback and GC9A01 display. TIM1 PWM fade on PA8 has
also been tested on hardware.

The HAL includes cooperative polling where applicable, plus opt-in `*-irq`
features for PFIC-based async I2C, UART, GPIO, ADC and SPI. See the
[`hasard-ch32` README](hasard-ch32/README.md) for feature flags, pin mappings
and wiring for each example. USART1 has no receive FIFO; drain incoming data
promptly, especially at 256000 baud. The HAL uses `riscv-rt`; its runtime and
feature requirements are documented in the crate README.

Every RISC-V platform HAL sits on the same `hasard-*` core: see
[Ecosystem](#ecosystem). All five RISC-V platforms and the standalone
BK7238 polling port are scaffolded by
[`hasard-cli`](#hasard-cli-from-zero-to-firmware-in-one-command).

<p align="center">
  <img src="pico2w.jpeg" alt="Raspberry Pi Pico 2 W running Embassy-RISCV" width="420">
</p>

## hasard-cli: from zero to firmware in one command

[`hasard-cli`](hasard-cli/) is the front door of the ecosystem. One command
scaffolds a complete project with compatible `hasard-*` dependencies, target
and linker configuration, a working example, wiring notes and (where
supported) a flash script.

```sh
cargo install hasard-cli

hasard-cli new my-pico2 --chip pico2 --example quirky
cd my-pico2
./flash.sh
```

Each generated project contains:

- a `Cargo.toml` with minimum compatible `hasard-*` versions from crates.io;
- `.cargo/config.toml` with the right target, linker and runner;
- a working example firmware (Quirky sprite, SSD1306, LD2410C radar, GC9A01 display, …);
- a `flash.sh` where the board supports scripted flashing, and a README with wiring.

| `--chip` | `--example` | Rust target |
|---|---|---|
| `esp32-c3` | `ld2410c`, `ssd1306`, `quirky`, `gc9a01`, `adc1`, `pwm-led-fade`, `gpio-irq-button`, `temp-sensor`, `rng`, `timer`, `sha256` | `riscv32imc-unknown-none-elf` |
| `bl616` | `quirky`, `ld2410c`, `gc9a01`, `boot-button`, `servo`, `flame-ssd1306`, `wdg-dma-ssd1306`, `trng`, `sha256`, `aes128`, `crypto`, `ssd1306-counter`, `rtos-ssd1306-counter`, `wifi-sdk-rust` | `riscv32imafc-unknown-none-elf` |
| `gd32vw553` | `quirky`, `quirky-async`, `st7789v`, `iwdg-reset`, `pwm-led-fade`, `adc-temp`, `gpio-irq-button`, `uart-dma-tx`, `uart-dma-rx`, `uart-dma-async`, `tim-capture`, `trng` | `riscv32imafc-unknown-none-elf` |
| `pico2` | `quirky` | `riscv32imac-unknown-none-elf` |
| `pico2-w` | `quirky`, `quirky-pio` | `riscv32imac-unknown-none-elf` |
| `bk7238` | `quirky` | `thumbv5te-none-eabi` (nightly + `build-std=core`) |
| `ch32v203c8t6` | `ssd1306`, `i2c-irq-ssd1306`, `aht10`, `lm75a`, `apds9960`, `apds9930`, `vl53l0x`, `ld2410c`, `uart-irq-ld2410c`, `uart-dma-tx`, `uart-dma-rx`, `uart-dma-irq`, `iwdg-reset`, `crc-test`, `tim2-capture`, `gpio-irq-button`, `adc1-pot`, `adc1-dma`, `spi1-loopback`, `gc9a01-quirky`, `pwm-led-fade`, `dma-mem2mem`, `spi1-dma-tx`, `spi1-dma-irq`, `spi1-dma-loopback` | `riscv32imac-unknown-none-elf` |

Run `hasard-cli new --help` to see all available chips and examples.

```sh
hasard-cli new my-radar --chip esp32-c3 --example ld2410c  # radar + display
hasard-cli new my-display --chip esp32-c3 --example gc9a01  # GC9A01 round SPI display
hasard-cli new my-bl616-quirky --chip bl616 --example quirky  # BL616 + SSD1306
hasard-cli new my-gd32 --chip gd32vw553 --example quirky  # GD32VW553 + SSD1306
hasard-cli new my-bk7238 --chip bk7238 --example quirky  # BK7238 (XH-WB3S) + SSD1306 + ltchiptool
hasard-cli new my-gd32-dma --chip gd32vw553 --example uart-dma-async  # GD32 async UART DMA echo
hasard-cli new my-gd32-adc --chip gd32vw553 --example adc-temp  # GD32 temperature/Vref ADC
hasard-cli new my-gd32-pwm --chip gd32vw553 --example pwm-led-fade  # GD32 timer PWM
hasard-cli new my-gd32-cap --chip gd32vw553 --example tim-capture  # GD32 timer input capture
hasard-cli new my-gd32-trng --chip gd32vw553 --example trng  # GD32 hardware TRNG
hasard-cli new my-esp32-adc --chip esp32-c3 --example adc1  # ESP32-C3 ADC1
hasard-cli new my-esp32-pwm --chip esp32-c3 --example pwm-led-fade  # ESP32-C3 LEDC PWM
hasard-cli new my-esp32-button --chip esp32-c3 --example gpio-irq-button  # ESP32-C3 GPIO IRQ
hasard-cli new my-ch32 --chip ch32v203c8t6 --example ssd1306  # CH32 SSD1306
hasard-cli new my-ch32-sensor --chip ch32v203c8t6 --example aht10  # CH32 AHT10 + OLED
hasard-cli new my-ch32-temp --chip ch32v203c8t6 --example lm75a  # CH32 LM75A + OLED
hasard-cli new my-ch32-prox --chip ch32v203c8t6 --example apds9960  # CH32 APDS-9960 + OLED
hasard-cli new my-ch32-light --chip ch32v203c8t6 --example apds9930  # CH32 APDS-9930 + OLED
hasard-cli new my-ch32-tof --chip ch32v203c8t6 --example vl53l0x  # CH32 VL53L0X + OLED
hasard-cli new my-ch32-radar --chip ch32v203c8t6 --example ld2410c  # CH32 LD2410C + OLED
hasard-cli new my-ch32-pwm --chip ch32v203c8t6 --example pwm-led-fade  # CH32 hardware PWM fade
hasard-cli new my-ch32-dma --chip ch32v203c8t6 --example dma-mem2mem  # CH32 DMA1 mem2mem
hasard-cli new my-ch32-spi-dma --chip ch32v203c8t6 --example spi1-dma-tx # CH32 SPI1 TX DMA
hasard-cli new my-ch32-spi-dma-irq --chip ch32v203c8t6 --example spi1-dma-irq # CH32 SPI1 TX DMA IRQ
hasard-cli new my-ch32-spi-dma-loopback --chip ch32v203c8t6 --example spi1-dma-loopback # CH32 SPI1 DMA loopback
hasard-cli new my-ch32-adc-dma --chip ch32v203c8t6 --example adc1-dma  # CH32 ADC1 DMA
hasard-cli new my-ch32-uart-dma --chip ch32v203c8t6 --example uart-dma-tx # CH32 USART1 TX DMA
hasard-cli new my-ch32-uart-rx --chip ch32v203c8t6 --example uart-dma-rx # CH32 USART1 RX DMA loopback
hasard-cli new my-ch32-uart-dma-irq --chip ch32v203c8t6 --example uart-dma-irq # CH32 USART1 DMA IRQ async
hasard-cli new my-ch32-iwdg --chip ch32v203c8t6 --example iwdg-reset # CH32 IWDG watchdog reset
hasard-cli new my-ch32-cap --chip ch32v203c8t6 --example tim2-capture # CH32 timer input capture
hasard-cli quirky                                          # mascot in your terminal
```

Full wiring, flashing and example details are in the
[CLI README](hasard-cli/README.md). The BL61x template includes a `flash.sh`
that requires the [Bouffalo Lab SDK](https://github.com/bouffalolab/bouffalo_sdk)
to add the bootheader and flash the board: set `BL_SDK_BASE` to your actual SDK
clone path (the `/path/to/bouffalo_sdk` shown in examples is a placeholder),
for example `BL_SDK_BASE=$HOME/bouffalo_sdk ./flash.sh`. See the
[`hasard-bl61x-hal` README](hasard-bl61x-hal/README.md) for the HAL limits.
For GD32VW553, the generated README covers GDLink, OpenOCD and UART ISP
flashing; the latter uses `TYUTOOL=1 ./flash.sh` with the board in ROM boot mode.

## Ecosystem

Everything is published as small, versioned `hasard-*` crates so you can pull
in exactly what you need: nothing else.

```text
┌────────────────────────────────────────────────────────────────────────────┐
│  TOOLING   hasard-cli: `cargo install hasard-cli`                        │
│                                ▼ scaffolds                                 │
┌────────────────────────────────────────────────────────────────────────────┐
│  PLATFORM  hasard-rp · hasard-esp32-c3-hal · hasard-bl61x-pac / -hal    │
│            hasard-gd32vw553-pac / -hal · hasard-ch32                     │
│            standalone ARM Thumb: hasard-bk7238-pac / -hal (polling)      │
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
| [`hasard-rp`](hasard-rp/) | `hasard_rp` | RP2350 HAL (0.9.4) |
| [`hasard-rp-pac`](hasard-rp-pac/) | `hasard_rp_pac` | RP2350 PAC (0.4.1) |
| [`hasard-esp32-c3-hal`](hasard-esp32-c3-hal/) | `hasard_esp32_c3_hal` | ESP32-C3 HAL (0.24.0) |
| [`hasard-bl61x-pac`](hasard-bl61x-pac/) | `hasard_bl61x_pac` | Bouffalo Lab BL616/BL618 PAC (0.4.0) |
| [`hasard-bl61x-hal`](hasard-bl61x-hal/) | `hasard_bl61x_hal` | Bouffalo Lab BL616/BL618 HAL (I2C0/UART0/SPI/GPIO/PWM/ADC/WDT/DMA/TRNG/SHA/AES/GMAC/GCM/`hasard-crypto`, 0.26.0) |
| [`hasard-gd32vw553-pac`](hasard-gd32vw553-pac/) | `hasard_gd32vw553_pac` | GigaDevice GD32VW553 PAC (0.1.3) |
| [`hasard-gd32vw553-hal`](hasard-gd32vw553-hal/) | `hasard_gd32vw553_hal` | GigaDevice GD32VW553 HAL (0.17.0) |
| [`hasard-ch32`](hasard-ch32/) | `hasard_ch32` | WCH CH32V203C8T6 HAL (0.20.0) |
| [`hasard-bk7238-pac`](hasard-bk7238-pac/) | `hasard_bk7238_pac` | Beken BK7238 PAC (0.1.0, standalone ARM Thumb polling port) |
| [`hasard-bk7238-hal`](hasard-bk7238-hal/) | `hasard_bk7238_hal` | Beken BK7238 polling HAL (boot runtime/GPIO/I2C2/UART/TIMER0/watchdog, 0.1.0) |

### Core and service crates

| Package | Library name | Role |
|---|---|---|
| [`hasard-net-async`](hasard-net-async/) | `hasard_net_async` | Async networking stack |
| [`hasard-cyw43`](hasard-cyw43/) | `hasard_cyw43` | CYW43 WiFi and Bluetooth driver |
| [`hasard-cyw43-pio`](hasard-cyw43-pio/) | `hasard_cyw43_pio` | RP2350 PIO transport for CYW43 |
| [`hasard-net-driver-channel`](hasard-net-driver-channel/) | `hasard_net_driver_channel` | Channel-based network drivers |
| [`hasard-net`](hasard-net/) | `hasard_net` | Xarxa-derived network stack |
| [`hasard-net-driver`](hasard-net/hasard-net-driver/) | `hasard_net_driver` | Network driver interface |
| `hasard-executor`, `hasard-executor-macros`, `hasard-executor-timer-queue` | `hasard_executor`, `hasard_executor_macros`, `hasard_executor_timer_queue` | Executor |
| `hasard-time`, `hasard-time-driver`, `hasard-time-queue-utils` | `hasard_time`, `hasard_time_driver`, `hasard_time_queue_utils` | Timekeeping |
| `hasard-sync` | `hasard_sync` | Synchronization primitives |
| [`hasard-futures`](hasard-futures/) | `hasard_futures` | Future combinators and utilities |
| [`hasard-rtos`](hasard-rtos/) | `hasard_rtos` | Experimental native BL61x RTOS 0.0.1 (WIP, not published or hardware-validated) |
| `hasard-embedded-hal` | `hasard_embedded_hal` | `embedded-hal` adapters |
| `hasard-usb-driver` | `hasard_usb_driver` | USB driver traits |
| [`hasard-usb`](hasard-usb/) | `hasard_usb` | Async USB device and host stack |
| [`hasard-usb-dfu`](hasard-usb-dfu/) | `hasard_usb_dfu` | USB DFU firmware updates |
| [`hasard-usb-logger`](hasard-usb-logger/) | `hasard_usb_logger` | USB serial logging |
| [`hasard-usb-synopsys-otg`](hasard-usb-synopsys-otg/) | `hasard_usb_synopsys_otg` | Synopsys OTG USB driver |
| [`hasard-boot`](hasard-boot/) | `hasard_boot` | Firmware bootloader and updates |
| [`hasard-crypto`](hasard-crypto/) | `hasard_crypto` | Embedded cryptography API |
| [`hasard-crypto-rand`](hasard-crypto-rand/) | `hasard_crypto_rand` | Operating-system random-number driver |
| [`hasard-crypto-rustcrypto`](hasard-crypto-rustcrypto/) | `hasard_crypto_rustcrypto` | RustCrypto software drivers |
| `hasard-hal-internal` | `hasard_hal_internal` | HAL internals |
| `hasard-unitrait`, `hasard-unitrait-macros` | `hasard_unitrait`, `hasard_unitrait_macros` | Global implementation traits |

For linking and flashing on the Pico 2 in RISC-V mode, use
[`rp2350-riscv-linker`](https://crates.io/crates/rp2350-riscv-linker) 0.2 or later.

### The wider `hasard-*` namespace

Beyond this repository, the same author publishes the display, sensor and
application crates that the CLI templates use:

- **Displays:** `hasard-ssd1306` (`-graphics`, `-sprites`, `-3d`, `-physics`),
  `hasard-st7789v` (`-graphics`, `-plot`, `-sprite`),
  [`hasard-gc9a01`](https://crates.io/crates/hasard-gc9a01) 0.4.1
  (GC9A01 round SPI TFT, RGB565, async `no_std`)
- **Sensors:** `hasard-aht10`, `hasard-lm75a`, `hasard-apds9930`,
  `hasard-apds9960`, `hasard-vl53l0x`, `hasard-am2302`, `hasard-gy-bmi160`,
  `hasard-hcsr04`, `hasard-hcsr505`, `hasard-gl5528`, `hasard-max4466`,
  `hasard-ttp223b`, `hasard-ky023-joystick`, `hasard-hall-analog`
- **Actuators:** `hasard-l9110-motor`, `hasard-piezo`, `hasard-pwm-buzzer`
- **Comms:** `hasard-ld2410` (mmWave radar), `hasard-rp-hc05` (Bluetooth),
  `hasard-mqtt-lite`
- **Utilities:** `hasard-async`, `hasard-mcycle`, `hasard-watchdog`

## Flagship feature: ESP-NOW

![CYW43-RISC-V ESP-NOW validation](hasard-cyw43/cyw43-riscv-espnow.png)

[`hasard-cyw43`](hasard-cyw43/) and [`hasard-cyw43-pio`](hasard-cyw43-pio/) provide the fork's
main hardware feature: bidirectional ESP-NOW communication on the Raspberry Pi
Pico 2 W. The Pico 2 W uses the RP2350 Hazard3 core and the CYW43439 radio
through the RISC-V PIO transport, and communicates with an ESP32-C3 Mini using
PING/PONG action frames.

This ESP-NOW validation is available in `hasard-cyw43` 0.7.3 and
`hasard-cyw43-pio` 0.9.2. It was introduced in the former `cyw43-riscv` 0.2.1
and `cyw43-pio-riscv` 0.2.1 packages. It was tested on hardware with sequence-number
validation, PONG matching, timeout detection and round-trip-time measurements.
In the recorded 1,000-exchange benchmark, all exchanges completed successfully
with zero transmission errors, invalid PONGs, unexpected PONGs and timeouts.

## Vision

Hasard is a **RISC-V-first** fork covering five async RISC-V platforms: the
**RP235x** (Pico 2 / Pico 2 W), **ESP32-C3**, **Bouffalo Lab BL616 / BL618**,
**GigaDevice GD32VW553**, and **WCH CH32**. It also carries a standalone
polling ARM Thumb port for the **Beken BK7238** (outside the RISC-V async
stack and not integrated with `hasard-executor`).
The goal is to make async embedded Rust with Embassy a first-class experience on
RISC-V microcontrollers, starting with the Hazard3 cores of the RP2350.

- **RISC-V first, plus the standalone BK7238 port.** This fork does not support
  Arm Cortex-M or the RP2040 (which has no RISC-V cores). Some inherited
  ARM-related metadata and code remain in crates awaiting cleanup; they do not
  imply general ARM support. The BK7238 PAC/HAL are a deliberate exception:
  a polling-only, classic-ARM Thumb port used for the XH-WB3S `quirky`
  example. For Arm Cortex-M or RP2040, use upstream Embassy.
- **Published on crates.io.** Fork packages use the `hasard-*` names; upstream
  crates outside this fork's published stack are not being renamed.
- **Consistent names.** Each Rust library uses its `hasard-*` package name, with
  underscores in Rust imports (for example `hasard_time`).

Use the `hasard-*` crates **together** to avoid duplicate or incompatible copies of Embassy
dependencies. Check crates.io for each package's availability.

### Current published versions

Latest local ecosystem versions updated on **2026-12-28**. Crates are versioned
independently; use the relevant crate README for setup and feature requirements.

| Area | Packages |
|---|---|
| Platforms | `hasard-rp` 0.9.4, `hasard-rp-pac` 0.4.1; `hasard-esp32-c3-hal` 0.24.0; `hasard-bl61x-pac` 0.4.0, `hasard-bl61x-hal` 0.26.0; `hasard-gd32vw553-pac` 0.1.3, `hasard-gd32vw553-hal` 0.17.0; `hasard-ch32` 0.20.0 |
| CLI and radio | `hasard-cli` 0.105.0, `hasard-cyw43` 0.7.3, `hasard-cyw43-pio` 0.9.2 |
| Async core | `hasard-executor` 0.6.0, `hasard-executor-macros` 0.3.3, `hasard-executor-timer-queue` 0.3.3, `hasard-futures` 0.1.3, `hasard-time` 0.5.2, `hasard-time-driver` 0.3.1, `hasard-time-queue-utils` 0.3.3, `hasard-sync` 0.3.2, `hasard-embedded-hal` 0.5.3, `hasard-hal-internal` 0.5.0 |
| Network, boot and crypto | `hasard-net-async` 0.9.3, `hasard-boot` 0.3.3; `hasard-crypto`, `hasard-crypto-rand`, `hasard-crypto-rustcrypto` and `hasard-crypto-test` 0.1.2 |
| USB | `hasard-usb` 0.3.3, `hasard-usb-dfu` 0.3.2, `hasard-usb-driver` 0.3.2, `hasard-usb-logger` 0.3.3, `hasard-usb-synopsys-otg` 0.3.3 |

The BK7238 PAC/HAL 0.1.0 and `hasard-cli` 0.105.0 are published releases.
The BK7238 port is standalone/polling and does not depend on the RISC-V async
crates.

Recent hardware additions include the Beken BK7238 XH-WB3S port (I2C2
SSD1306, UART2 logs, TIMER0 time driver, watchdog refresh); ESP32-C3 ADC1,
LEDC PWM, GPIO IRQ, eFuse, WDT and SYSTIMER; GD32 DMA, SPI, PWM, watchdog,
ADC, timer capture and TRNG; BL616 TRNG, SHA-1/224/256/384/512/512T,
SHA-512-224/SHA-512-256, AES-128/AES-256 ECB/CBC/CTR, GMAC/GHASH, AES-GCM and
HMAC-SHA `hasard-crypto` drivers; and CH32 async IRQ drivers for I2C, UART,
EXTI GPIO, ADC and SPI, TIM1–TIM4 PWM, CRC/IWDG and DMA. Matching `hasard-cli`
templates are listed above. The BL616 SDK-backed WiFi, SDK FreeRTOS and Pico
2 W ESP-NOW PING/PONG validations are also available. The native
[`hasard-rtos`](hasard-rtos/) experiment remains WIP and unpublished.

## Package migration

<details>
<summary>Former <code>*-riscv</code> packages → Hasard packages (click to expand)</summary>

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
| `embassy-futures` | `hasard-futures` |

</details>

The migration updates package names, Rust library names, internal dependencies,
macros and examples to the `hasard-*` namespace. Replace old dependency keys
and Rust imports, for example `embassy-time` and `embassy_time`, with
`hasard-time` and `hasard_time`. This is a source-breaking change; update
feature lists as well as imports. The executor's `embassy-time-driver` feature
is now `hasard-time-driver`.

`hasard-futures` is the forked futures crate used by the Hasard crates.
`hasard-time-queue-utils` also uses Hasard metadata and provides
`from_hasard_waker`; its historical ABI symbols are unchanged.

`hasard-usb` and its DFU, logger, and Synopsys OTG integrations use
Hasard-namespaced dependencies. The DFU crate uses `hasard-boot` and
`hasard-crypto`; none of these packages depend on corresponding `embassy-*`
packages.

## Quick start (RP235x)

Use these compatible dependency versions:

```toml
[dependencies]
hasard-rp = { version = "0.9.4", features = ["rp235xa", "time-driver", "critical-section-impl", "imagedef-none"] }
hasard-hal-internal = "0.5"
hasard-time = "0.5"
hasard-executor = { version = "0.6.0", features = ["platform-riscv32", "executor-thread"] }
hasard-sync = "0.3"
rp2350-riscv-linker = "1.0.0"
```

```sh
rustup target add riscv32imac-unknown-none-elf
cargo build --release --target riscv32imac-unknown-none-elf
```

See the [`hasard-rp` README](hasard-rp/README.md) for the full setup.

For the other platforms, start from the platform README:

- ESP32-C3: [`hasard-esp32-c3-hal` README](hasard-esp32-c3-hal/README.md)
  (target `riscv32imc-unknown-none-elf`).
- Bouffalo Lab BL61x: [`hasard-bl61x-hal` README](hasard-bl61x-hal/README.md) and
  [`hasard-bl61x-pac` README](hasard-bl61x-pac/README.md)
  (target `riscv32imafc-unknown-none-elf`).
- GigaDevice GD32VW553: [`hasard-gd32vw553-hal` README](hasard-gd32vw553-hal/README.md)
  and [`hasard-gd32vw553-pac` README](hasard-gd32vw553-pac/README.md)
  (target `riscv32imafc-unknown-none-elf`).
- WCH CH32V203C8T6: [`hasard-ch32` README](hasard-ch32/README.md)
  (target `riscv32imac-unknown-none-elf`).

## RISC-V networking

[`hasard-net-async`](hasard-net-async/) brings Embassy networking to this RISC-V ecosystem.
It uses local, versioned network dependencies rather than Git dependencies.

This repository also provides the pinned Xarxa sources needed by `hasard-net-async`:

- [`hasard-net`](hasard-net/): network stack package.
- [`hasard-net-driver`](hasard-net/hasard-net-driver/): driver interface package.

The Rust library names are `hasard_net_async`, `hasard_net`, and
`hasard_net_driver`, respectively.

These networking forks are published under the same repository and are not replacements for upstream
Xarxa or upstream Embassy outside RISC-V projects.

## Tested features

The following configurations and behaviors have been exercised; this is not an
exhaustive peripheral or hardware-support matrix.

- **RP2350 HAL and PAC:** `rp235xa` and `rp235xb` on
  `riscv32imac-unknown-none-elf`, including a release check for `rp235xa`.
  The HAL has also been tested on RP2350 hardware. PSRAM support is not
  implemented.
- **ESP32-C3 HAL:** `hasard-esp32-c3-hal` 0.24.0 release builds on
  `riscv32imc-unknown-none-elf`. Hardware validation covers ADC1 blocking and
  IRQ reads, LEDC PWM fade on GPIO8, GPIO9 BOOT-button IRQ waits, UART, I2C,
  SPI2 loopback, temperature/RNG/SYSTIMER/SHA-256 templates, WDT/eFuse access,
  and the SHA/AES/HMAC/RSA crypto accelerators; see the
  [`hasard-esp32-c3-hal` README](hasard-esp32-c3-hal/README.md).
- **GD32VW553 PAC/HAL:** HAL 0.17.0 provides I2C, UART, GPIO, SPI, DMA, PWM,
  watchdog, ADC, SysTimer, timer capture and TRNG drivers. Hardware validation
  covers the blocking and async I2C/UART/GPIO paths, ST7789V SPI/DMA, PWM,
  IWDG, internal ADC channels, timer capture and TRNG; see
  [GD32VW553 status](#gd32vw553-status).
- **GC9A01 display:** `hasard-gc9a01` 0.4.0, `Spi2`, `gc9a01` HAL example,
  and `hasard-cli` `esp32-c3` / `gc9a01` template. SPI mode 0, MSB first;
  `CS`, `DC`, `RST`, `SCL`, `SDA`, GND/VCC; no `MISO`, `BL`, or `BLK` if not
  present. `CLK_GATE` is enabled so SPI transfers do not time out. Hardware
  tested; generated `gc9a01` project checked against `hasard-esp32-c3-hal`
  0.4.0.
- **BL61x PAC/HAL:** PAC 0.4.0 and HAL 0.26.0 support BL616/BL618; the PAC
  corrects the BL616 I2C
  `config` layout (10-bit address at 8:17, packet length at 20:27; PAC 0.3.0
  had the BL602/BL702 layout and left displays black). Release builds for
  `bl616` and `bl618`, with and without `rt`, on
  `riscv32imafc-unknown-none-elf`, plus SVD, memory map and IRQ consistency
  checks and a `riscv-rt` 0.18 link test. DMA (4 channels) and the IR receiver
  are complete; EMAC/AUADC/AUDAC are `bl618`-only. The HAL provides a BL616
  I2C0 driver (blocking/async `embedded-hal`, bus recovery, configurable
  polling timeout) and the `hasard-cli` `bl616` / `quirky` SSD1306 template
  with a `flash.sh` that uses the Bouffalo Lab SDK (via `BL_SDK_BASE`) to add
  the bootheader and flash the board. The I2C0/SSD1306 path is
  hardware-validated on a BL616DK board. CLIC-backed I2C IRQ waits and a
  TIMER0 time driver are also available. HAL 0.26.0 adds SEC_ENG TRNG,
  SHA-1/224/256/384/512/512T/512-224/512-256, AES-128/AES-256 ECB/CBC/CTR,
  GMAC/GHASH, AES-GCM and HMAC-SHA hardware-backed `hasard-crypto` drivers;
  SHA, AES, GCM and HMAC vectors have been hardware-validated.
- **BK7238 PAC/HAL:** `hasard-bk7238-pac` 0.1.0 and
  `hasard-bk7238-hal` 0.1.0 build for `thumbv5te-none-eabi` with nightly +
  `build-std=core` and pass library checks on `thumbv7em-none-eabihf` with
  and without default features. Hardware validation on NiceMCU XH-WB3S covers
  the `quirky` SSD1306 OLED over I2C2 (P24/P26), UART2 logs (P0/P1),
  TIMER0 64-bit microsecond clock and watchdog refresh; see
  [BK7238 standalone port](#bk7238-standalone-port).
- **CH32V203C8T6 HAL:** `hasard-ch32` 0.20.0 builds for
  `riscv32imac-unknown-none-elf`; the HAL includes I2C1/I2C2, USART1, EXTI,
  ADC1, SPI1/SPI2, TIM1–TIM4 PWM, DMA1 and CRC. Hardware validation covers I2C IRQ
  transactions with an SSD1306, USART1 polling/IRQ and 256000-baud LD2410C
  reception, EXTI button input, ADC1 IRQ reads, SPI1 IRQ loopback and GC9A01,
  TIM1 PWM LED fade, DMA1 mem2mem (u8/u16/u32), SPI1 TX DMA1 CH3 (polling + IRQ async) and SPI1 full-duplex DMA loopback, ADC1 DMA burst read, USART1 TX DMA, USART1 DMA RX/TX loopback (blocking + IRQ async), IWDG watchdog reset, TIM input capture loopback, and CRC.
  See the [CH32 validation details](#ch32v203c8t6-hardware-validation)
  and the crate README for pin assignments and limitations.
- **CYW43 and PIO:** bidirectional ESP-NOW PING/PONG communication with an
  ESP32-C3 Mini on Pico 2 W hardware. A 1,000-exchange run completed without
  transmission errors, invalid or unexpected PONGs, or timeouts. CYW43 LED and
  OLED use have also been exercised.
- **Networking:** `hasard-net-async` with `medium-ethernet,ipv4` has been
  checked. This is not a hardware network integration test.
- **Targeted crate tests:** executor and queue-waker behavior, unitrait/UI,
  time and queues, CYW43, and embedded-HAL checks have been exercised. These
  do not represent a full test matrix for every crate feature or example.

## Contributing

Issues and reports about odd behaviour, in particular on the Hasard interrupt code, are welcome in the
[issue tracker](https://github.com/jorgeandrecastro/Hasard/issues). Changes that reintroduce
Arm or RP2040 support are out of scope for this fork.

## License

The Hasard crates forked from Embassy retain the original MIT OR Apache-2.0 license terms and
copyright notices:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

The integrated [`hasard-net`](hasard-net/) and [`hasard-net-driver`](hasard-net/hasard-net-driver/)
sources retain the upstream 0-Clause BSD license. The `hasard-rp-pac` register definitions are generated
from the Pico SDK SVD files and keep their BSD-3-Clause license. The
[`hasard-bl61x-pac`](hasard-bl61x-pac/) SVD derives from Bouffalo Lab's
[`bl-pac`](https://github.com/bouffalolab/bl-pac) (Mulan PSL v2) with additions from
the [`bouffalo_sdk`](https://github.com/bouffalolab/bouffalo_sdk) headers (BSD-3-Clause);
see its `NOTICE`.

## Acknowledgements

Hasard is an unofficial, independent project with a RISC-V-first philosophy. It is a fork of
selected Embassy crates and includes the Xarxa network stack. Credit for the original work goes
to their respective authors and contributors:

- [Embassy](https://github.com/embassy-rs/embassy)
- [Xarxa](https://github.com/embassy-rs/xarxa)

The original copyright and license notices are preserved in the corresponding directories.
Hasard is not affiliated with or endorsed by the Embassy or Xarxa projects

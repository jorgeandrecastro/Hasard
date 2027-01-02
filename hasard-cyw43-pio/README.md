# hasard-cyw43-pio

> **Published replacement:** `hasard-cyw43-pio` replaces the formerly published `cyw43-pio-riscv`.
> See the project repository for the publication status of the Hasard packages.
> Upstream license and attribution notices are retained.

Unofficial, RISC-V-first fork of Embassy's PIO driver for the CYW43 half-duplex SPI bus on the
RP2350, including the Pico 2 W. It uses `hasard-rp` and `hasard-cyw43`;
it does not support RP2040 or Arm.

## Version 0.10.1

Version 0.10.1 aligns the `hasard-rp` dependency to 0.13.1 (including the
targeted `RESETS` and SHA-256 driver fixes). `hasard-cyw43` remains 0.8.0 and
`hasard-futures` 0.1.3, matching the Pico 2 W templates in `hasard-cli` 0.119.0.

## Version 0.10.0

Version 0.10.0 aligns `hasard-cyw43` to 0.8.0 and `hasard-rp` to 0.11.0.

## Version 0.9.1

Version 0.9.1 requires `hasard-rp` 0.9.1 and `hasard-cyw43` 0.7.2. It
updates `hasard-futures` to 0.1.3. The `hasard-net-async` development
dependency moves to 0.9.2.

## Version 0.10.2

Version 0.10.2 requires `hasard-rp` 0.15.4. Use the same HAL version throughout
the application to avoid incompatible peripheral types.

## Version 0.8.3

Version 0.8.3 updates the dependency set to `hasard-rp` 0.8.2,
`hasard-cyw43` 0.7.1 and `hasard-futures` 0.1.2. The `hasard-net-async`
development dependency moves to 0.9.1.

## Version 0.8.2

Version 0.8.2 requires `hasard-rp` 0.8.1, which exports the experimental
`pio_programs::st7789v` module omitted from 0.8.0.

## Version 0.8.0

`hasard-cyw43-pio` 0.8.0 depends on `hasard-rp` 0.8. That release splits the PIO
driver into modules and fixes several PIO bugs; public paths under
`hasard_rp::pio` are unchanged, so no source change is needed in this crate or in
applications using `PioSpi`. Use a single `hasard-rp` version in your dependency
tree: a 0.7 and a 0.8 copy are incompatible and would be built side by side.

## Package name migration

The Rust library was renamed from `cyw43_pio` to `hasard_cyw43_pio` in
0.5.0. Update imports and macro paths; this is a source-breaking change. For
current releases, add the package directly without a `package` alias:

```toml
[dependencies]
hasard-cyw43-pio = "0.10"
```

## ESP-NOW RISC-V transport

![CYW43-RISC-V ESP-NOW validation](../hasard-cyw43/cyw43-riscv-espnow.png)

`hasard-cyw43-pio` provides the RP2350 PIO half-duplex SPI transport used by
[`hasard-cyw43`](../hasard-cyw43/) for ESP-NOW action-frame communication. This is a
key hardware feature of the fork: a Raspberry Pi Pico 2 W exchanges PING/PONG
ESP-NOW frames bidirectionally with an ESP32-C3 Mini.

Standalone source examples and the benchmark report are available in
[`hasard-cyw43/exemples/espnow-pico2w`](../hasard-cyw43/exemples/espnow-pico2w/README.md)
and [`Benchmraks.md`](../hasard-cyw43/exemples/espnow-pico2w/Benchmraks.md). The PIO
package itself is not expanded with those example binaries.

The transport uses separate TX and RX DMA channels to communicate reliably
with the CYW43439. The ESP-NOW validation exercises action-frame reception,
response transmission, sequence-number matching, timeout handling and RTT
measurement. It is an experimental hardware feature, not a standard
ESP-NOW API from upstream Embassy.

The Rust library name is `hasard_cyw43_pio`.
Use the matching forked packages together:

```toml
[dependencies]
hasard-cyw43 = { version = "0.8" }
hasard-cyw43-pio = { version = "0.10" }
hasard-rp = { version = "0.15.4", features = ["rp235xa"] }
```

Select `rp235xb` instead for an RP2350B. The current `PioSpi::new` takes
separate TX and RX DMA channels and a clock divider scaled by 256, as in the
in-repository upstream-derived implementation. The fork uses the upstream
MIT OR Apache-2.0 licenses.

## Development

Run these commands from the `hasard-cyw43-pio` directory. Install the RISC-V target if needed:

```sh
rustup target add riscv32imac-unknown-none-elf
```

Check the integration with the HAL, CYW43 driver and RISC-V networking stack:

```sh
# RP2350A
cargo check --test compatibility --target riscv32imac-unknown-none-elf --features hasard-rp/rp235xa

# RP2350B with defmt
cargo check --test compatibility --target riscv32imac-unknown-none-elf --features hasard-rp/rp235xb,defmt
```

Make sure only one copy of `hasard-rp` is built:

```sh
cargo tree --target riscv32imac-unknown-none-elf --features hasard-rp/rp235xa -d
```

Generate the documentation:

```sh
cargo doc \
    --target riscv32imac-unknown-none-elf \
    --features hasard-rp/rp235xa \
    --no-deps \
    --document-private-items
```

Before packaging, publish `hasard-time` 0.5.2, `hasard-executor` 0.4.2,
`hasard-embedded-hal` 0.5.2, `hasard-cyw43` 0.7.2, `hasard-rp` 0.9.1,
and the compatibility-test dependency `hasard-net-async` 0.9.2.
Package and publish with the RP2350A target configuration:

```sh
cargo package \
    --target riscv32imac-unknown-none-elf \
    --features hasard-rp/rp235xa
cargo publish --dry-run \
    --target riscv32imac-unknown-none-elf \
    --features hasard-rp/rp235xa
cargo publish \
    --target riscv32imac-unknown-none-elf \
    --features hasard-rp/rp235xa
```

## Credits and license

This is Hasard's unofficial, independent RISC-V-first fork of
[Embassy's `cyw43-pio`](https://github.com/embassy-rs/embassy/tree/main/cyw43-pio).
All credit for the original work goes to Embassy and its contributors. The
original MIT OR Apache-2.0 terms and copyright notices are retained. This
independent fork focuses on RISC-V and is not affiliated with or endorsed by Embassy.
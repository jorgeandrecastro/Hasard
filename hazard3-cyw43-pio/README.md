# hazard3-cyw43-pio

> **Published replacement:** `hazard3-cyw43-pio` replaces the formerly published `cyw43-pio-riscv`.
> See the project repository for the publication status of the Hazard3 packages.
> Upstream license and attribution notices are retained.

Unofficial, RISC-V-first fork of Embassy's PIO driver for the CYW43 half-duplex SPI bus on the
RP2350, including the Pico 2 W. It uses `hazard3-rp` and `hazard3-cyw43`;
it does not support RP2040 or Arm.

## Version 0.9.1

Version 0.9.1 requires `hazard3-rp` 0.9.1 and `hazard3-cyw43` 0.7.2. It
updates `hazard3-futures` to 0.1.3. The `hazard3-net-async` development
dependency moves to 0.9.2.

## Version 0.9.0

Version 0.9.0 requires `hazard3-rp` 0.9.0. Use the same HAL version throughout
the application to avoid incompatible peripheral types.

## Version 0.8.3

Version 0.8.3 updates the dependency set to `hazard3-rp` 0.8.2,
`hazard3-cyw43` 0.7.1 and `hazard3-futures` 0.1.2. The `hazard3-net-async`
development dependency moves to 0.9.1.

## Version 0.8.2

Version 0.8.2 requires `hazard3-rp` 0.8.1, which exports the experimental
`pio_programs::st7789v` module omitted from 0.8.0.

## Version 0.8.0

`hazard3-cyw43-pio` 0.8.0 depends on `hazard3-rp` 0.8. That release splits the PIO
driver into modules and fixes several PIO bugs; public paths under
`hazard3_rp::pio` are unchanged, so no source change is needed in this crate or in
applications using `PioSpi`. Use a single `hazard3-rp` version in your dependency
tree: a 0.7 and a 0.8 copy are incompatible and would be built side by side.

## Package name migration

The Rust library was renamed from `cyw43_pio` to `hazard3_cyw43_pio` in
0.5.0. Update imports and macro paths; this is a source-breaking change. For
current releases, add the package directly without a `package` alias:

```toml
[dependencies]
hazard3-cyw43-pio = "0.9"
```

## ESP-NOW RISC-V transport

![CYW43-RISC-V ESP-NOW validation](../hazard3-cyw43/cyw43-riscv-espnow.png)

`hazard3-cyw43-pio` provides the RP2350 PIO half-duplex SPI transport used by
[`hazard3-cyw43`](../hazard3-cyw43/) for ESP-NOW action-frame communication. This is a
key hardware feature of the fork: a Raspberry Pi Pico 2 W exchanges PING/PONG
ESP-NOW frames bidirectionally with an ESP32-C3 Mini.

Standalone source examples and the benchmark report are available in
[`hazard3-cyw43/exemples/espnow-pico2w`](../hazard3-cyw43/exemples/espnow-pico2w/README.md)
and [`Benchmraks.md`](../hazard3-cyw43/exemples/espnow-pico2w/Benchmraks.md). The PIO
package itself is not expanded with those example binaries.

The transport uses separate TX and RX DMA channels to communicate reliably
with the CYW43439. The ESP-NOW validation exercises action-frame reception,
response transmission, sequence-number matching, timeout handling and RTT
measurement. It is an experimental hardware feature, not a standard
ESP-NOW API from upstream Embassy.

The Rust library name is `hazard3_cyw43_pio`.
Use the matching forked packages together:

```toml
[dependencies]
hazard3-cyw43 = { version = "0.7" }
hazard3-cyw43-pio = { version = "0.9" }
hazard3-rp = { version = "0.9", features = ["rp235xa"] }
```

Select `rp235xb` instead for an RP2350B. The current `PioSpi::new` takes
separate TX and RX DMA channels and a clock divider scaled by 256, as in the
in-repository upstream-derived implementation. The fork uses the upstream
MIT OR Apache-2.0 licenses.

## Development

Run these commands from the `hazard3-cyw43-pio` directory. Install the RISC-V target if needed:

```sh
rustup target add riscv32imac-unknown-none-elf
```

Check the integration with the HAL, CYW43 driver and RISC-V networking stack:

```sh
# RP2350A
cargo check --test compatibility --target riscv32imac-unknown-none-elf --features hazard3-rp/rp235xa

# RP2350B with defmt
cargo check --test compatibility --target riscv32imac-unknown-none-elf --features hazard3-rp/rp235xb,defmt
```

Make sure only one copy of `hazard3-rp` is built:

```sh
cargo tree --target riscv32imac-unknown-none-elf --features hazard3-rp/rp235xa -d
```

Generate the documentation:

```sh
cargo doc \
    --target riscv32imac-unknown-none-elf \
    --features hazard3-rp/rp235xa \
    --no-deps \
    --document-private-items
```

Before packaging, publish `hazard3-time` 0.5.2, `hazard3-executor` 0.4.2,
`hazard3-embedded-hal` 0.5.2, `hazard3-cyw43` 0.7.2, `hazard3-rp` 0.9.1,
and the compatibility-test dependency `hazard3-net-async` 0.9.2.
Package and publish with the RP2350A target configuration:

```sh
cargo package \
    --target riscv32imac-unknown-none-elf \
    --features hazard3-rp/rp235xa
cargo publish --dry-run \
    --target riscv32imac-unknown-none-elf \
    --features hazard3-rp/rp235xa
cargo publish \
    --target riscv32imac-unknown-none-elf \
    --features hazard3-rp/rp235xa
```

## Credits and license

This is Hazard3's unofficial, independent RISC-V-first fork of
[Embassy's `cyw43-pio`](https://github.com/embassy-rs/embassy/tree/main/cyw43-pio).
All credit for the original work goes to Embassy and its contributors. The
original MIT OR Apache-2.0 terms and copyright notices are retained. This
independent fork focuses on RISC-V and is not affiliated with or endorsed by Embassy.
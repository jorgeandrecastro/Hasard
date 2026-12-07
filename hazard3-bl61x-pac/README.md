# hazard3-bl61x-pac

Peripheral Access Crate (PAC) for the **Bouffalo Lab BL616 / BL618** microcontrollers
(RISC-V T-Head E907 core, up to 320 MHz, FPU + DSP, CLIC with 64 interrupts).

It is part of the [Hazard3](https://github.com/jorgeandrecastro/Hazard3) ecosystem,
Embassy's RISC-V fork: it replaces an older, unmaintained BL616 PAC and serves as the
basis for `hazard3-bl61x-hal`, usable with `hazard3-executor`,
`hazard3-time`, and `hazard3-sync`.

## Status: 0.2.0, PAC generated

| Item | State |
|---|---|
| Memory map and base addresses (datasheet v2.5 + SDK) | done, `src/memory_map.rs` |
| SVD completed from the SDK | done, `svd/bl616-sdk.svd` (33 SVD peripherals, 651 registers, 3040 fields; 12 `todo` placeholders removed), checked by `tools/check_svd.py` |
| External interrupts | done, 61 named IRQs over 64 CLIC lines (`patches/interrupts.yaml`), `ExternalInterrupt` enum and `device.x`, checked by `tools/check_interrupts.py` |
| `svd2rust` generation | done, `./generate.sh` (svd2rust 0.37.1 + settings + form), self re-exports fixed |
| TODO placeholders | done, no `todo` register or module; `tools/check_todos.py` in CI |
| Release build (`bl616` / `bl618`, with/without `rt`) | done |
| Link test with `riscv-rt` 0.18 | done, minimal binary + `#[external_interrupt]` + `memory.x` (`REGION_*`) |
| CLIC startup / runtime | to do |
| `bl616` / `bl618` register features | to do (memory map only) |
| Test on real hardware | to do |

See `svd/README.md` for details on what was fixed and the remaining limitations.

## Origin and licenses

The base SVD comes from [bouffalolab/bl-pac](https://github.com/bouffalolab/bl-pac) (Mulan PSL v2); the added
registers and interrupt table come from the [bouffalo_sdk](https://github.com/bouffalolab/bouffalo_sdk)
(headers under the BSD-3-Clause license). Attributions are in `NOTICE`. The third-party `bl61x-pac` crate is
GPL-3.0-only: none of its files are used here.

## Usage

```toml
[dependencies]
hazard3-bl61x-pac = { version = "0.2", features = ["bl616"] } # or "bl618"
```

Rust target: `riscv32imafc-unknown-none-elf`.

## Regenerating the PAC

```bash
# place svd/BL616.svd, then:
./generate.sh

# or regenerate the SVD and IRQ table from a bouffalo_sdk clone:
BOUFFALO_SDK=/path/to/bouffalo_sdk ./generate.sh
```

`svd2rust-settings.yaml` enables the `riscv_config` rendering used by `riscv-rt` 0.18:
`ExternalInterrupt` is generated in `src/interrupt.rs` and the matching `PROVIDE(...)`
entries are written to `device.x`.

## Features

| Feature | Effect |
|---|---|
| `bl616` (default) | common peripherals |
| `bl618` | BL618 target flag; register gating is still to do (EMAC and audio are currently generated for both targets) |
| `rt` (default) | `riscv-rt` runtime and `device.x` |
| `critical-section` | single-hart implementation |
| `memory-x` | provides `memory.x` to the linker |

## License

Dual-licensed, at your option:

- Apache License 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT ([LICENSE-MIT](LICENSE-MIT))

Any contribution submitted for inclusion is placed under this dual license, with no
additional conditions.

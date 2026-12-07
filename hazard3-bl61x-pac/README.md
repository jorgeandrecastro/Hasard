# hazard3-bl61x-pac

Peripheral Access Crate (PAC) for the **Bouffalo Lab BL616 / BL618** microcontrollers
(RISC-V T-Head E907 core, up to 320 MHz, FPU + DSP, CLIC with 64 interrupts).

It is part of the [Hazard3](https://github.com/jorgeandrecastro/Hazard3) ecosystem,
Embassy's RISC-V fork: it replaces an older, unmaintained BL616 PAC and serves as the
basis for a future `hazard3-bl616-hal`, usable with `hazard3-executor`,
`hazard3-time`, and `hazard3-sync`.

## Status: 0.1.0, PAC generated

| Item | State |
|---|---|
| Memory map and base addresses (datasheet v2.5 + SDK) | done, `src/memory_map.rs` |
| SVD completed from the SDK | done, `svd/bl616-sdk.svd` (33 peripherals, 662 registers, 3040 fields), checked by `tools/check_svd.py` |
| CLIC 64-interrupt table | done, `patches/interrupts.yaml` |
| `svd2rust` generation | done, `./generate.sh` (svd2rust 0.37.1 + form), self re-exports fixed |
| Release build (`bl616` / `bl618`, with/without `rt`) | done |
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
hazard3-bl61x-pac = { version = "0.1", features = ["bl616"] } # or "bl618"
```

Rust target: `riscv32imafc-unknown-none-elf`.

## Regenerating the PAC

```bash
# place svd/BL616.svd, then:
./generate.sh
```

## Features

| Feature | Effect |
|---|---|
| `bl616` (default) | common peripherals |
| `bl618` | adds EMAC, MJPEG, DVP, Display, Audio ADC/DAC, PSRAM |
| `rt` (default) | `riscv-rt` runtime and `device.x` |
| `critical-section` | single-hart implementation |
| `memory-x` | provides `memory.x` to the linker |

## License

Dual-licensed, at your option:

- Apache License 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT ([LICENSE-MIT](LICENSE-MIT))

Any contribution submitted for inclusion is placed under this dual license, with no
additional conditions.

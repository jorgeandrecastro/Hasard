# hasard-bl61x-pac

Peripheral Access Crate (PAC) for the **Bouffalo Lab BL616 / BL618** microcontrollers
(RISC-V T-Head E907 core, up to 320 MHz, FPU + DSP, CLIC with 64 interrupts).

It is part of the [Hasard](https://github.com/jorgeandrecastro/Hasard) ecosystem,
Embassy's RISC-V fork: it replaces an older, unmaintained BL616 PAC and serves as the
basis for `hasard-bl61x-hal`, usable with `hasard-executor`,
`hasard-time`, and `hasard-sync`.

## Status: 0.4.0, PAC generated

| Item | State |
|---|---|
| Memory map and base addresses (datasheet v2.5 + SDK) | done, `src/memory_map.rs`, checked against the SVD by `tools/check_memory_map.py` |
| SVD completed from the SDK | done, `svd/bl616-sdk.svd` (33 SVD peripherals, 664 registers, 3140 fields; all `todo` placeholders removed), checked by `tools/check_svd.py` |
| DMA | done, 34 registers (14 global + 4 channels × 5), names/access/reset from SDK + RM |
| IR | done, 9 BL616/BL618 receiver registers from the RM (BL602 transmit registers removed) |
| External interrupts | done, 61 named IRQs over 64 CLIC lines (`patches/interrupts.yaml`), `ExternalInterrupt` enum and `device.x`, checked by `tools/check_interrupts.py` |
| `svd2rust` generation | done, `./generate.sh` (svd2rust 0.37.1 + settings + form), self re-exports fixed |
| TODO placeholders | done, no `todo` register or module; `tools/check_todos.py` in CI |
| Release build (`bl616` / `bl618`, with/without `rt`) | done |
| Link test with `riscv-rt` 0.18 | done, minimal binary + `#[external_interrupt]` + `memory.x` (`REGION_*`) |
| CLIC startup / runtime | to do: `riscv-rt` 0.18 has no CLIC or external-interrupt dispatch; needs a runtime and a hardware test |
| `bl616` / `bl618` register features | done: EMAC, AUADC and AUDAC are gated behind `bl618` |
| Test on real hardware | done for BL616 `I2C0` through `hasard-bl61x-hal` (SSD1306 on a BL616DK board); the CLIC runtime is still to do |

See `svd/README.md` for details on what was fixed and the remaining limitations.

## What's new in 0.4.0 (breaking)

- The BL616 I2C `config` register now uses the layout from
  `drivers/lhal/include/hardware/i2c_reg.h` in the Bouffalo SDK:
  `slave_address` is 10 bits at 8:17 and `packet_length` is 8 bits at
  20:27. Version 0.3.0 generated the BL602/BL702 layout instead (7-bit
  address at 8:14, packet length at 16:23), which programmed every I2C
  packet with the wrong address/length. Code that touched these fields
  must be updated; the `slave_address` writer now takes a `u16`.
- `tools/sdk2svd.py` corrects these two fields during SVD generation so
  the fix survives regeneration with `./generate.sh`.

## What's new in 0.3.0

- DMA is complete: 34 registers, 4 channels (`C0..C3`), per-channel source/destination/LLI/control/config, with access and reset from the BL616/BL618 RM.
- IR now models the BL616/BL618 receiver only: 9 IRRX registers. The BL602 transmit registers have been removed.
- EMAC, AUADC and AUDAC are gated behind the `bl618` feature.
- `tools/check_memory_map.py` checks the hand-written memory map against the SVD, block sizes and extra SDK blocks. `DVP2AXI1_BASE`, GPIP and TIMER block sizes are fixed.
- Register-level access is derived from field access: all-read registers are read-only and all-write registers are write-only.
- The CLIC runtime limitation is documented below; no unvalidated runtime is included.

## Origin and licenses

The base SVD comes from [bouffalolab/bl-pac](https://github.com/bouffalolab/bl-pac) (Mulan PSL v2); the added
registers and interrupt table come from the [bouffalo_sdk](https://github.com/bouffalolab/bouffalo_sdk)
(headers under the BSD-3-Clause license). Attributions are in `NOTICE`. The third-party `bl61x-pac` crate is
GPL-3.0-only: none of its files are used here.

## Usage

```toml
[dependencies]
hasard-bl61x-pac = { version = "0.4", features = ["bl616"] } # or "bl618"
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
| `bl618` | BL618 target flag; enables EMAC, AUADC and AUDAC (the SVD has no registers for DVP, MJPEG or PSRAM) |
| `rt` (default) | `riscv-rt` runtime and `device.x` |
| `critical-section` | single-hart implementation |
| `memory-x` | provides `memory.x` to the linker |

## CLIC runtime limitation

`riscv-rt` 0.18 only supports the standard RISC-V trap modes: it writes `mtvec` in direct
or vectored mode (0 or 1), does not program `mtvt` or CLIC mode 3, and routes external
interrupts through `_dispatch_core_interrupt` instead of the `__EXTERNAL_INTERRUPTS` table
generated from `ExternalInterrupt`.

The BL616/BL618 CLIC is at `0xE080_0000`. The SDK sets `mtvec = handler | 3`, `mtvt`
(CSR 0x307), `CLICCFG`, `MINTTHRESH` and the `CLICINT` entries. Using the generated
`ExternalInterrupt` enum with CLIC therefore requires a custom runtime:

- configure CLIC mode and `mtvt`;
- enable the used lines through `CLICINT[i].IE` and set priorities;
- override `_dispatch_core_interrupt` or provide a custom trap entry so IDs 16..79 reach
  `_dispatch_external_interrupt`;
- validate at least one IRQ on hardware.

This is documented but not implemented here. The PAC registers used by the polling
I2C driver were validated on a BL616DK board, but CLIC dispatch itself is still
out of scope. The PAC itself (registers, interrupt enum, `device.x`) is complete.

## License

Dual-licensed, at your option:

- Apache License 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT ([LICENSE-MIT](LICENSE-MIT))

Any contribution submitted for inclusion is placed under this dual license, with no
additional conditions.

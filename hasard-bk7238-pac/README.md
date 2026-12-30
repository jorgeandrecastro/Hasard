# hasard-bk7238-pac

Peripheral Access Crate (PAC) for the **Beken BK7238** microcontroller
(Wi-Fi 802.11b/g/n + Bluetooth LE 5.2 combo SoC, up to 160 MHz, 288 KiB
SRAM, 2/4 MiB SiP flash), as found on the NiceMCU WB3S development board.

It lives in the Hasard repository layout (same generation pipeline as
`hasard-gd32vw553-pac`: SDK headers -> completed SVD -> `svd2rust` +
`form`), but it is a **standalone port**: this repository's executor and
time crates target RISC-V cores only, and the BK7238 core is a
Thumb-capable 32-bit core of an older generation (classic exception
vectors, per-mode stacks, IRQ/FIQ routing through ICU). Existing
executor backends cover newer core profiles and reject this one, so
nothing here depends on an executor. The register definitions are
executor-independent; the companion crate `hasard-bk7238-hal` 0.2.0
provides the boot runtime and polling drivers (GPIO, I2C2, UART1/UART2,
TIMER0 time driver, watchdog refresh) used by the `quirky` example,
validated on a NiceMCU XH-WB3S board. Async/interrupt support would
require a new platform backend, which is out of scope for the PAC.

This port exists so an already-owned board does not sit idle in a
drawer. It makes no claim of compatibility with the RISC-V crates of
this repository beyond sharing the crate layout.

## Status: 0.1.0, PAC generated

| Item | State |
|---|---|
| Memory map and base addresses (datasheet DS-BK7238-E15 V2.1 + SDK headers + SDK linker layout) | done, `src/memory_map.rs`, checked against the SVD by `tools/check_memory_map.py` |
| SVD generated from the SDK headers (BK7238 view) | done, `svd/bk7238-sdk.svd` (19 peripheral instances incl. derived UART2, 291 registers, 1038 fields, 26 IRQ/FIQ lines), checked by `tools/check_svd.py` |
| Interrupts | done as data: SVD `<interrupt>` elements and `IRQ_*`/`FIQ_*` constants in `src/memory_map.rs` (from `intc_pub.h`), kept in sync by `tools/check_interrupts.py`. No generated interrupt enum (see "Runtime" below) |
| `svd2rust` generation | done, `./generate.sh` (svd2rust 0.37.1 + form; interrupt-stripped SVD copy for codegen, see `tools/strip_interrupts.py` and `tools/drop_interrupt_module.py`) |
| TODO placeholders | done, no `todo` register or module; `tools/check_todos.py` in CI |
| Release build (default / no-default-features, bare-metal check target and host) | done |
| Runtime (vectors, boot, linker) | not included in this crate (register definitions only): the companion `hasard-bk7238-hal` 0.2.0 provides the classic vector table, reset handler and `bk7238.x`, built for `thumbv5te-none-eabi` with nightly + `build-std=core` |
| Test on real hardware | **validated** through the companion `hasard-bk7238-hal` 0.2.0 on NiceMCU XH-WB3S: the `quirky` SSD1306 OLED demo runs over I2C2 on P24/P26, logs on UART2 P0/P1, uses the TIMER0 tick and feeds the bootloader-enabled watchdog |

See `svd/README.md` for the generation details, the SDK quirks worked
around in `tools/sdk2svd.py`, and the known limitations.

## Origin and licenses

Register/field definitions come from the register macros of the Beken
FreeRTOS SDK release 3.0.x headers (`beken378/driver/*`, BK7238 view),
Copyright Beken Corporation. The clone used during generation is a
public mirror of the official 3.0.X release archive (MIT licence,
Copyright (c) 2025 Sparkleiot); individual Beken headers also carry MIT
notices. The SDK itself is **not** redistributed here (local clones in
git-ignored `third_party/` only) and this crate contains no SDK source
code: only register facts (offsets, bit positions) and names. See
`NOTICE`. This crate's own code is dual-licensed MIT OR Apache-2.0,
like the rest of Hasard.

## Usage

```toml
[dependencies]
hasard-bk7238-pac = { version = "0.1" }
```

There is no `rt` feature: the PAC is register definitions only, usable
from any HAL/runtime port. For firmware use the companion HAL:

```toml
[dependencies]
hasard-bk7238-hal = { version = "0.1", features = ["critical-section-impl", "time-driver"] }
```

`.cargo/config.toml` in this crate points `cargo build` at a generic
bare-metal check target; that target is a compile check for the register
code, **not** the BK7238 core.

## Regenerating the PAC

```bash
git clone --depth 1 --filter=blob:none --sparse \
  https://github.com/YanMinge/beken_freertos_sdk_release.git \
  third_party/beken_freertos_sdk_release
git -C third_party/beken_freertos_sdk_release sparse-checkout set \
  beken378/driver beken378/app/config
./generate.sh   # or: BK7238_SDK=/path/to/sdk ./generate.sh
```

`tools/sdk2svd.py` turns the BK7238 view of the headers into
`svd/bk7238-sdk.svd`; the SVD is complete (registers, fields and
per-peripheral interrupts), so unlike the BL61x PAC there is no
`svdtools` patch step: corrections live in the tables of
`sdk2svd.py` (`PERIPHS`, `SKIP_NAMES`, `SKIP_PATTERNS`, templates).

## Features

| Feature | Effect |
|---|---|
| `bk7238` (default) | Chip flag, parity with the other Hasard-layout PACs; currently gates nothing (single-chip crate) |

## Runtime limitation

The BK7238 core uses the classic exception model: a vector table with
reset, undefined-instruction, SVC, prefetch/data abort, IRQ and FIQ
entries, banked stacks per mode, and interrupt routing through the ICU
block at `0x0080_2000`. There is no vector-table-offset register of the
newer core profiles, no system control block, and stable rustc ships no
bare-metal target for this core generation.

Consequences, handled outside this PAC by `hasard-bk7238-hal`:

- boot code (vector table, mode stacks, `.data`/`.bss` setup) is written
  for this chip in the HAL `rt` module, in the style of the SDK
  `boot_vectors.S`;
- runnable code is built for the Tier-3 `thumbv5te-none-eabi` target
  with nightly Rust and `-Z build-std=core` (no custom target JSON is
  needed with the current built-in target specification);
- the generated interrupt machinery of the default rendering (enum,
  vector table symbol, trait impl for a different profile) is stripped
  at generation time instead of being shipped misleadingly.

The PAC registers themselves are plain `vcell`-backed MMIO definitions
and compile for any target; the subset used by the companion HAL has
been exercised on XH-WB3S silicon.

## Known limitations (0.1.0)

- Field access and resets: the SDK headers carry neither. Every field
  is exposed read-write with no per-register reset value.
- SDK headers are family-wide: conditional compilation selects the
  BK7238 view. Family bits that remain defined unconditionally in a
  BK7238 header (e.g. some ICU status bits) are kept as-is.
- GPIO: the header describes pins 0-39; the QFN32 BK7238 bonds pins up
  to P28. The extra config registers are mirrors of the same block.
- SECURITY, FFT, JPEG, USB, SDIO, I2S/audio: family blocks without a
  BK7238 register view in the datasheet scope of this PAC are not
  included (SECURITY_BASE is listed in `memory_map.rs`, IRQ_SEC in the
  interrupt table). Wi-Fi/BLE radio registers live in the vendor
  prebuilt libraries; their FIQ lines are attached to ICU in the SVD.
- RTC: the BK7238 calendar registers sit inside the SYS_CTRL range
  (own peripheral at `SYS_CTRL + 0x154`); the `rtc_reg.h` view of the
  SDK is gated to another family member and is not used.
- TIMER period registers alias the `TIMERx_CNT` registers in the SDK
  (`REG_TIMERCTLA_PERIOD_ADDR(n)`), so they are not separate registers.
- TIMER live read-data registers are missing from the generated register
  block: it has `timer0_2_read_ctl` (+0x10) and `timer3_5_read_ctl`
  (+0x50) but not `TIMER0_2_READ_VALUE` (+0x14, and the analogous
  timer3-5 register). The HAL latches a group with `READ_CTL` and reads
  the value with a volatile MMIO read at `TIMER_BASE + 0x14`; a future
  regeneration should add these registers to the SVD.
- PWM function-select fields are macro-indexed per pin in the header
  and are omitted (reported by the generator); the channel fields of
  each group control register are expanded.

## License

Dual-licensed, at your option:

- Apache License 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT ([LICENSE-MIT](LICENSE-MIT))

Any contribution submitted for inclusion is placed under this dual license, with no
additional conditions.

# hasard-gd32vw553-pac

Peripheral Access Crate (PAC) for the **GigaDevice GD32VW553** microcontroller
(RISC-V Nuclei N307 core, RV32IMAFC, up to 160 MHz, single-precision FPU,
ECLIC with 116 interrupt sources, Wi-Fi 6 + Bluetooth LE 5.2 radio).

It is part of the [Hasard](https://github.com/jorgeandrecastro/Hasard) ecosystem,
Embassy's RISC-V fork: generated the same way as `hasard-bl61x-pac` (SVD completed
from the vendor SDK headers, then `svd2rust` + `form`) and intended as the basis
for a future `hasard-gd32vw553-hal`, usable with `hasard-executor`, `hasard-time`
and `hasard-sync`.

## Status: 0.1.4, PAC generated and documented through hardware validation

| Item | State |
|---|---|
| Memory map and base addresses (datasheet Rev1.5 + SDK `gd32vw55x.h`) | done, `src/memory_map.rs`, checked against the SVD by `tools/check_memory_map.py` |
| SVD generated from the SDK headers | done, `svd/gd32vw553-sdk.svd` (34 peripherals incl. instances, 464 registers, 1788 fields, 77 named ECLIC interrupts), checked by `tools/check_svd.py` |
| DMA | done, 52 registers (4 global + 8 channels × 6), offsets/fields from `gd32vw55x_dma.h` |
| External interrupts | done, 77 named IRQs from `IRQn_Type` in `gd32vw55x.h` (`ExternalInterrupt` enum and `device.x`), checked by `tools/check_interrupts.py` |
| `svd2rust` generation | done, `./generate.sh` (svd2rust 0.37.1 + settings + form), self re-exports fixed |
| TODO placeholders | done, no `todo` register or module; `tools/check_todos.py` in CI |
| Release build (with/without `rt`) | done |
| Link test with `riscv-rt` 0.18 | done, minimal binary + `#[external_interrupt]` + `memory.x` |
| ECLIC startup / runtime | to do: `riscv-rt` 0.18 has no ECLIC or external-interrupt dispatch; needs a runtime and a hardware test |
| Test on real hardware | done for the I2C0/GPIO/RCU/ECLIC/SysTimer/SPI0 paths through `hasard-gd32vw553-hal`: the CLI `gd32vw553` templates (`quirky`, `quirky-async`, `st7789v`) validated on a GD32VW553-IOT-V2 style board; other peripherals untested on silicon |

See `svd/README.md` for the generation details, the SDK quirks worked around in
`tools/sdk2svd.py`, and the known limitations.

## Origin and licenses

Register/field definitions come from the register macros of the
[GD32VW55x Firmware Library](https://github.com/GigaDevice-GD32-MCU/GD32VW55x_Firmware_Library)
V1.6.0 SPL headers (`gd32vw55x_*.h`, BSD-3-Clause); base addresses and the IRQn
table come from its `gd32vw55x.h` (Apache-2.0). Everything was cross-checked
against the [GD32VW55x Wi-Fi BLE SDK](https://github.com/GigaDeviceSemiconductor/GD32VW55x_WiFi_BLE_SDK)
headers and the GD32VW553xx Datasheet Rev1.5. The SDKs themselves are **not**
redistributed here (local clones in git-ignored `third_party/` only) and their
license agreements restrict SDK use to GigaDevice devices; see `NOTICE`.
This crate's own code is dual-licensed MIT OR Apache-2.0, like the rest of Hasard.

## Usage

```toml
[dependencies]
hasard-gd32vw553-pac = { version = "0.1" }
```

Rust target: `riscv32imafc-unknown-none-elf`.

## Regenerating the PAC

```bash
git clone --depth 1 https://github.com/GigaDevice-GD32-MCU/GD32VW55x_Firmware_Library third_party/GD32VW55x_Firmware_Library
./generate.sh   # or: GD32VW55X_SDK=/path/to/GD32VW55x_Firmware_Library ./generate.sh
```

`tools/sdk2svd.py` turns the SPL headers into `svd/gd32vw553-sdk.svd`; the SVD is
complete (per-peripheral interrupts included), so unlike the BL61x PAC there is
no `svdtools` patch step: corrections live in the tables of `sdk2svd.py`
(`TEMPLATE_REGS`, `EXPANDED_REGS`, `IRQ_MAP`, `SKIP_BITS`).

`svd2rust-settings.yaml` enables the `riscv_config` rendering used by `riscv-rt` 0.18:
`ExternalInterrupt` is generated in `src/interrupt.rs` and the matching `PROVIDE(...)`
entries are written to `device.x`.

## Features

| Feature | Effect |
|---|---|
| `gd32vw553` (default) | GD32VW553K (QFN32, 2 MB flash) and GD32VW553H (QFN40, 4 MB flash): same registers and memory map, only the flash size differs (`memory_map.rs`, `memory.x`) |
| `rt` (default) | `riscv-rt` runtime and `device.x` |
| `critical-section` | single-hart implementation |
| `memory-x` | provides `memory.x` to the linker (FLASH 0x0800_0000/4M, RAM 0x2000_0000/320K) |

## ECLIC runtime limitation

`riscv-rt` 0.18 only supports the standard RISC-V trap modes: it writes `mtvec` in
direct or vectored mode (0 or 1), does not program `mtvt` (CSR 0x307) or ECLIC
mode 3, and routes external interrupts through `_dispatch_core_interrupt` instead
of the `__EXTERNAL_INTERRUPTS` table generated from `ExternalInterrupt`.

The N307 ECLIC is at `0xD200_0000`. The SDK (`gd32vw55x_eclic.h`) sets
`mtvec = handler | 3`, `mtvt`, ECLIC control registers and the per-line
config/control entries. Using the generated `ExternalInterrupt` enum with ECLIC
therefore requires a custom runtime (same status as the BL61x CLIC note):

- configure ECLIC mode and `mtvt`;
- enable the used lines and set priorities/levels;
- override the trap entry so IDs ≥ 16 reach the external dispatch;
- validate at least one IRQ on hardware.

This is documented but not implemented here. The PAC registers are generated from
the tested SPL headers but have not been validated on silicon yet. (Verified
during the 0.1.0 link test: enabling `riscv-rt/custom-interrupts` fails to link
on the missing `_dispatch_core_interrupt`, exactly as described above; the
default configuration links cleanly with `memory.x` and `device.x`.)

## Known limitations (0.1.0)

- Field access and resets: the SPL headers carry neither. Every field is exposed
  read-write with no per-register reset value (the SVD device default is 0).
- TIMER: TIMER1 is the only 32-bit counter (`CNT32`/`CARL32`/`CHxVAL32` in the
  header), so it defines its own register block; TIMER0 defines the 16-bit block
  that TIMER2/TIMER5/TIMER15/TIMER16 derive from. In `CHCTL0`/`CHCTL1` the
  input-capture fields (`CHxCAPPSC`/`CHxCAPFLT`) overlap the output-compare
  fields: the output-compare view (first in the header) is kept. TIMER5 is a
  basic timer without channels but shares the TIMER0 block.
- WIFI/BLE radio: no register definitions exist in the SPL headers, so `WIFI`
  is an interrupts-only peripheral (all Wi-Fi/BLE/ISO-BT interrupt lines);
  svd2rust emits no Rust type for a register-less peripheral, the lines live
  in `ExternalInterrupt`/`device.x` only. Register-level Wi-Fi control lives
  in the SDK's prebuilt libraries.
- `GPIO_PIN_*` mask defines and `EXTI_SS_MASK` are not register fields and are
  skipped by the generator.

## License

Dual-licensed, at your option:

- Apache License 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT ([LICENSE-MIT](LICENSE-MIT))

Any contribution submitted for inclusion is placed under this dual license, with no
additional conditions.

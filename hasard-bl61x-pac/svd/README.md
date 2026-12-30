# SVD files

- `bl616.svd`: official SVD from https://github.com/bouffalolab/bl-pac
  (`bl616/bl616.svd`, commit eb62bbb), copied without modification. Mulan PSL
  v2 license (`LICENSE-MulanPSL-2.0`).
- `bl616-sdk.svd`: **the file used by `generate.sh`**. It is produced by
  `tools/sdk2svd.py` from the previous file and `bouffalo_sdk`; do not edit it
  by hand, fix the script or `patches/bl616.yaml` instead.

## Changes in 0.3.0

- DMA: 34 registers, 14 global and 4 channels x 5 (`C0..C3` at
  `0x100 + 0x100*n`), with the access and reset values from the BL616/BL618 RM
  0.95.
- IR: 9 registers of the BL616/BL618 receiver replace the BL602 block; the
  transmit registers absent from the manual were removed.
- Corrected GPIP (0x400) and TIMER (0x100) block sizes; documented
  `DVP2AXI1_BASE`.
- `tools/check_memory_map.py` checks the memory map; `tools/gate_bl618.py`
  filters EMAC, AUADC and AUDAC outside `bl618`.
- Read-only registers are generated read-only, write-only registers are
  generated write-only.

## What the official SVD was missing (checked against the SDK)

| Peripheral | Official SVD | After `sdk2svd.py` |
|---|---|---|
| GLB | 105 of 173 SDK offsets, missing fields | 173 registers, SDK access and reset values |
| HBN | 14 registers, 12 incomplete | 23 registers (+ 2 retained RTC registers) |
| PDS | no SDK register (only touch) | 24 SDK registers + retained touch |
| AON, CCI, MCU_MISC, TZC_SEC, TZC_NSEC | missing | added (PERMIT, which overlapped TZC_SEC, removed) |
| TIMER, PWM | 1 register each | 40 and 13 registers |
| UART, SPI, I2C | incomplete | missing registers and fields added |
| IR | 9 BL602 registers (transmit + receive) | 9 IRRX registers of the BL616/BL618, block replaced |
| DMA | 14 global registers, unknown fields | 34 registers: 14 global + 4 channels x 5 |
| Interrupts | none | 61 named IRQs (64 CLIC lines, 3 RESERVED) in `patches/interrupts.yaml` |

The SVD `<width>` (64) is reduced to 32. The GPIP (0x400) and TIMER (0x100)
block sizes were corrected from the datasheet: the official SVD made them
overlap AGC and IR.

`src/memory_map.rs` is compared with the SVD by `tools/check_memory_map.py`
(bases, blocks, registers outside blocks). `DVP2AXI1_BASE` (0x2005_8000) and the
MIX/PHY/SEC_DBG/SF_CTRL_BUF/MM_MISC blocks come from `bl616.h` and are checked
separately.

## Known limits

- For TIMER, PWM, UART, SPI and I2C, the SDK headers specify neither access nor
  reset values: the added fields are read/write with reset 0 (approximate).
- DMA and IR are confirmed by the manual (RM 0.95): status bits are read-only,
  `w1c`/`w` clears, resets of `irrx_config` (0x2), `irrx_int_sts` (0x0700_0700)
  and `irrx_pw_config` (0x2327_0D47). The BL616/BL618 IR is a receiver: the
  transmit registers of the BL602 SVD were removed.
- AON: two registers (0xF00 `hbnram_ctrl`, 0xF04 `hbnram_r0`) are not in the
  header `struct` and are not included.
- Peripherals without usable registers are not exposed by the PAC: AGC, SEC,
  DBI, ISO11898, FLASH, SDU, PSRAM, EFUSE, DVP, MJPEG, SDH (USB was already
  empty in the SVD). Their addresses remain in `memory_map.rs`; they can be
  reintroduced with reliable definitions.
- Peripherals not cross-checked against the SDK: GPIP, I2S, USB; the BL618
  peripherals `AUADC`, `AUDAC` and `EMAC` are exposed behind `bl618`, but without
  dedicated SDK verification.
- TIMER at offset 0: `timer_tccr` (Timer Clock Source), identified from
  `timer_reg.h`.
- Interrupt numbers are those of the SDK (CLIC number = 16 + external line);
  their descriptions are generic because some SDK comments are clearly wrong.

## Regenerate

```bash
git clone --depth 1 https://github.com/bouffalolab/bouffalo_sdk
python3 tools/sdk2svd.py ./bouffalo_sdk   # requires gcc (preprocesses lhal headers)
python3 tools/check_svd.py svd/bl616-sdk.svd
python3 tools/check_memory_map.py
python3 tools/check_todos.py svd/bl616-sdk.svd
python3 tools/check_interrupts.py
```

`svd2rust-settings.yaml` must be present: it produces `ExternalInterrupt` and
`device.x` via the `riscv_config` renderer of svd2rust.

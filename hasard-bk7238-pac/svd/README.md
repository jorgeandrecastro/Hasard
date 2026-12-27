# SVD files

- `bk7238-sdk.svd`: **the file used by `generate.sh`**. It is produced by
  `tools/sdk2svd.py` from the Beken FreeRTOS SDK 3.0.x headers
  (`beken378/driver/*`, BK7238 view); do not edit it by hand — fix the
  script instead (tables `PERIPHS`, `SKIP_NAMES`, `SKIP_PATTERNS`,
  GDMA/GPIO templates).

## What the generator does (noted against the headers)

| Topic | Handling |
|---|---|
| Conditional compilation | evaluated for `CFG_SOC_NAME = SOC_BK7238` with the numeric config of `sys_config_bk7238.h`; values such as `SOC_BK7252N` branches drop out |
| Register defines | `(BASE + n * 4)` forms only; `*_MASK` defines are never registers; base aliases (`REG_GPIO_CFG_BASE_ADDR`) are skipped |
| Fields | sequential sections following Beken header style: `*_POSI`/`*_MASK` pairs, contiguous mask-only fields, then single-bit defines; overlaps keep the first field and are reported |
| Fixed-value defines | power/reset words, enum values, wakeup values, … skipped via `SKIP_PATTERNS`/`SKIP_NAMES` (every candidate is reported on stderr) |
| Shared fields | `GCFG_*` GPIO config fields expanded to all 40 pin-config registers; `GDMA_X_*` channel-0 fields expanded to the 6 GDMA channels (conf/int_cnts/mux_reqs); UART1/UART2 field sections shared by the register pair (UART2 `derivedFrom` UART1) |
| PWM groups | macro-indexed groups expanded: 3 groups × 12 registers at stride `0x40`, channel fields of the group control register expanded from `PWM_GROUP_*_BIT(x)` |
| TIMER periods | `REG_TIMERCTLA_PERIOD_ADDR(n)` aliases `TIMERn_CNT` (same address in the driver), so no separate period registers |
| CALENDAR | registers inside the SYS_CTRL range (word offsets `0x55..`): own peripheral at `SYS_CTRL + 0x154` |
| Interrupts | 26 lines from `intc_pub.h` (BK7238 branch): IRQ 0-15 (gaps at 4 and 10), FIQ 16-31 (gaps at 23/24/25/27); radio/misc FIQ lines attached to ICU (no register block in this PAC) |
| Access / resets | absent from the SDK headers: `read-write` fields, no per-register `resetValue` (SVD default = 0) |

`src/memory_map.rs` is compared with the SVD by
`tools/check_memory_map.py` (bases, blocks, constants outside the SVD:
ITCM/RAM memories, APB window, SECURITY block).

## Code generation

`generate.sh` feeds svd2rust an interrupt-stripped copy
(`tools/strip_interrupts.py`): the default rendering would emit
interrupt machinery for a different core profile. The committed SVD
keeps the `<interrupt>` elements for documentation and for the
cross-check against `src/memory_map.rs`.

## Known limitations

- Field access and resets are unknown from the headers (see above).
- Some headers define family-generic bits unconditionally (e.g. parts
  of the ICU status/wakeup sections); they are kept faithfully.
- GPIO pins 32-39 config registers come from the family header; the
  QFN32 BK7238 bonds pins up to P28.
- SECURITY/FFT/JPEG/USB/SDIO/I2S/audio blocks and the Wi-Fi/BLE radio
  registers have no BK7238 register view in this PAC (see root README).

## Regenerating

```bash
git clone --depth 1 --filter=blob:none --sparse \
  https://github.com/YanMinge/beken_freertos_sdk_release.git \
  third_party/beken_freertos_sdk_release
git -C third_party/beken_freertos_sdk_release sparse-checkout set \
  beken378/driver beken378/app/config
python3 tools/sdk2svd.py third_party/beken_freertos_sdk_release
python3 tools/check_svd.py svd/bk7238-sdk.svd
python3 tools/check_memory_map.py
python3 tools/check_todos.py svd/bk7238-sdk.svd
python3 tools/check_interrupts.py   # after ./generate.sh (compares SVD and memory_map.rs)
```

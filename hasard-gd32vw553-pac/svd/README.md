# SVD files

- `gd32vw553-sdk.svd`: **the file used by `generate.sh`**. It is produced by
  `tools/sdk2svd.py` from the SPL headers of the GD32VW55x Firmware Library
  V1.6.0; do not edit it by hand — fix the script instead (tables `PERIPHS`,
  `TEMPLATE_REGS`, `EXPANDED_REGS`, `IRQ_MAP`, `SKIP_BITS`).

## What the generator does (noted against the headers)

| Topic | Handling |
|---|---|
| Per-instance registers (`GPIO_CTL(gpiox)`, `TIMER_CTL0(timerx)`, `USART_CTL0(usartx)`, `I2C_CTL0(i2cx)`) | one defining block + `derivedFrom` instances (GPIOA→B/C, I2C0→1, USART0→UART1/2) |
| DMA registers | the explicit `CH0..CH7` macros (52 registers); the parameterised `DMA_CHCTL(channel)` aliases are ignored |
| Indexed registers | `CAU_GCMCCMCTXSx`/`CAU_GCMCTXSx` x=0..7 (SDK `gcmccmctxs[8]`/`gcmctxs[8]`), `HAU_CTXS` 0..53 (`hau_ctxs_bak[54]`) |
| Template fields (`ADC_SAMPTX_SPTN`, `DMA_CHXCTL_CHEN`, `EFUSE_AESKEY_AESKEY`, `RTC_ALRMXTD_SCU`, `SYSCFG_TIMERxCFG_TSCFG0`, `FMC_WFT_WIFI_TRIM`...) | expanded to the real registers (`TEMPLATE_REGS`); any unmatched field fails generation |
| Masks (`GPIO_PIN_*`, `EXTI_SS_MASK`) | skipped (`SKIP_BITS` / PIN_ prefix) |
| 32-bit TIMER | `CNT32`/`CARL32`/`CHxVAL32` exist only for TIMER1: TIMER1 defines a 32-bit block, TIMER0 the 16-bit block, TIMER2/5/15/16 derive from it |
| TIMER CHCTL0/1 | input-capture fields (`CHxCAPPSC`/`CHxCAPFLT`) overlap the output-compare fields: the output-compare view (first in the header) is kept, overlaps are reported |
| Interrupts | 77 named `IRQn_Type` IRQs (`gd32vw55x.h`), assigned per peripheral (`IRQ_MAP`, values checked); `HAU_TRNG` shared by HAU/TRNG; WIFI/BLE/ISO-BT/LA attached to the WIFI peripheral (registers absent from the SPL headers) |
| Instance bases | checked against the kit macros and datasheet Rev1.5 (table 2-2); generation fails if the SDK changes |
| Access / resets | absent from the SPL headers: `read-write` fields, no per-register `resetValue` (SVD default = 0) |

`src/memory_map.rs` is compared with the SVD by `tools/check_memory_map.py` (bases,
blocks, constants outside the SVD: FLASH/ROM/SRAM/EFUSE_RO/QSPI_MEM/BLE/WIFI_RF/RFI/
buses/ECLIC/SysTimer).

## Cross-check against the Wi-Fi BLE SDK (2026-12, at 0.1.0 generation)

The SPL headers bundled in the Wi-Fi BLE SDK (`MSDK/plf/GD32VW55x_standard_peripheral`)
and the Firmware Library V1.6.0 give identical REG32/BIT/BITS macros, except
`TIMER_IRMP` + `TIMER_IRMP_CI3_RMP`, present only in V1.6.0 (hence in this SVD).
The `*_BASE` values of both `gd32vw55x.h` files are identical.
The `IRQn_Type` tables carry the same values on both sides; only names of
vectors 74/75 and 95/102-112 were renamed between 2023 and 2026
(`WIFI_PROT`→`WIFI_TRIGGER`, `WIFI_INTGEN`→`WIFI_MAC`, `BLE_POWER_STATUS`→`PMU`,
`BLE_*`→`WIFI_*` for SW_TRIG/FINE_TIMER_TARGET/STAMP_TARGETx/ENCRYPTION_ENGINE/
SLEEP_MODE/HALF_SLOT/FIFO_ACTIVITY/ERROR/FREQ_SELECT): this SVD uses the
V1.6.0 names, values are unchanged.

## Known limitations

- Field access and resets are unknown from the SPL headers (see above):
  to be confirmed against the User Manual in a later pass.
- TIMER5 (basic timer, no channels) and TIMER15/16 (16-bit) share the TIMER0
  block; channel registers are reserved/absent there in silicon.
- WIFI: no registers in the SPL headers (the Wi-Fi MAC lives in the SDK's
  prebuilt binaries) — interrupts-only peripheral.
- ECLIC (0xD2000000) and SysTimer (0xD1000000) of the N307: addresses in
  `memory_map.rs`, no register block in the SVD (the `riscv`/`riscv-rt` PACs
  handle the core); ECLIC dispatch requires a custom runtime (see root README).

## Regenerating

```bash
git clone --depth 1 https://github.com/GigaDevice-GD32-MCU/GD32VW55x_Firmware_Library third_party/GD32VW55x_Firmware_Library
python3 tools/sdk2svd.py third_party/GD32VW55x_Firmware_Library
python3 tools/check_svd.py svd/gd32vw553-sdk.svd
python3 tools/check_memory_map.py
python3 tools/check_todos.py svd/gd32vw553-sdk.svd
python3 tools/check_interrupts.py   # after ./generate.sh (compares src/interrupt.rs and device.x)
```

`svd2rust-settings.yaml` must be present: it produces `ExternalInterrupt` and
`device.x` through svd2rust's `riscv_config` rendering.

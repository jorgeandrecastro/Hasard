# hasard-bl61x-wifi (WIP)

BL616/BL618 WiFi integration for the Hasard ecosystem.

Design goal: **reuse Bouffalo proprietary WiFi blobs/firmware, do not rewrite them**.
Provide Rust glue so WiFi is exposed through `hasard-net-driver` /
`hasard-net-driver-channel` / `hasard-net-async` (Embassy-style control/runner).

Status: scaffold / bring-up (not hardware-validated, not published).

## RTOS backends (feature flag)
- `sdk-c` / `sdk-rtos`: Bouffalo SDK FreeRTOS/C bring-up path (reference/stable path).
- `native-rtos`: `hasard-rtos` native scheduler + `rtos_al` shim (WIP, no SDK FreeRTOS).

Both coexist; select via Cargo features.

## Build/link (BL616)
```sh
# native-rtos path (WIP)
BL_SDK_BASE=/path/to/bouffalo_sdk \
  cargo build --release --target riscv32imafc-unknown-none-elf \
  --manifest-path hasard-bl61x-wifi/Cargo.toml \
  --no-default-features --features blobs,native-rtos
```
Links (native path): `libfhost_bl616_default + libmacsw_bl616 + libmacsw_config_bl616_default` (do not also link `wl80211` to avoid duplicate macif symbols).

## Expected result (current native-rtos smoke binary)
`/tmp/wifi-native` (built with `blobs,native-rtos`, calls `init_minimal()` then sleeps) is **link/flash smoke only**:
- Build+link OK. Flash OK when bootloader handshake is done.
- No visible OLED/UART proof of WiFi yet (RF/platform IRQ init incomplete on native path). A hang/crash on boot is possible.
- Real validation target: scan/connect on BL616DK (hardware).

## Flash gotcha (critical)
- BL616 ROM bootloader needs BOOT held at reset (`BLFlashCommand` shows `cpu reset flag is False`). Do the sequence: **BOOT maintenu -> tap RESET -> relâcher BOOT -> Enter** when prompted.
- WiFi/blob-linked ELF contains `SHAREDRAM` LOAD at RAM VMA (`0x62fc...`) with code at flash (`0xa000...`); plain `objcopy -O binary` fills the gap => ~1GB bin. Exclude RAM sections:
```sh
riscv64-unknown-elf-objcopy -O binary -R SHAREDRAM -R .bss -R .uninit -R .heap -R .stack app.elf app.bin
```

## Notes / limits
- `sdk-c`/SDK FreeRTOS path is the stable WiFi reference (uses Bouffalo platform init).
- `native-rtos` (hasard-rtos) is validated for scheduler/tick/sleep/mutex on BL616, but **WiFi bring-up is blocked** without the proprietary RF/PHY/platform init and MAC IRQ wiring (blobs + phyrf/platform pieces). `init_minimal()` on native-rtos is smoke/debug only.
- Blobs are proprietary (Bouffalo SDK); not reimplemented. No commit/publish until validated on real hardware.

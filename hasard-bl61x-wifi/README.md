# hasard-bl61x-wifi (WIP)

BL616/BL618 WiFi integration for the Hasard ecosystem.

Design goal: **reuse Bouffalo proprietary WiFi blobs/firmware, do not rewrite them**.
Provide Rust glue so WiFi is exposed through `hasard-net-driver` /
`hasard-net-driver-channel` / `hasard-net-async` (Embassy-style control/runner).

Status: scaffold / bring-up (not hardware-validated, not published).

## Shape

- `new()` -> `(NetDriver, Control, Runner)`; `NetDriver` plugs into `hasard-net-async`.
- `lwip_shim` (feature `blobs`): replaces SDK lwIP netif glue; routes RX to channel.
- `rtos_shim` / `platform_shim` (feature `blobs`): linkable stubs for blob symbols (WIP).
- `build.rs`: links prebuilt SDK libs when `BL_SDK_BASE`/`BL_WIFI_LIB_DIR` is set.

## SDK blobs (BL616)

- `components/wireless/wl80211/lib/libwl80211_bl616.a`
- `components/wireless/wifi6/fhost/lib/libfhost_bl616_default.a`
- (+ macsw/macsw_config/platform/fw/radio blobs as required by the final link)

## Notes

- Blobs are not standalone: they expect RTOS/macsw/platform symbols; the shim layer supplies/bridges them.
- No commit/publish until validated on real hardware.

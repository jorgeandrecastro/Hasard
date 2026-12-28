//! Raw FFI surface for Bouffalo BL61x WiFi blobs (no rewrite).
//!
//! Signatures mirror the SDK C headers (`wifi_mgmr.h`/`wl80211.h` / macsw).
//! Link only when proprietary blobs/platform shim are provided (`feature=blobs`).

#![allow(non_camel_case_types, dead_code)]

use core::ffi::c_void;

pub type wifi_interface_t = *mut c_void;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iovec {
    pub iov_base: *mut c_void,
    pub iov_len: usize,
}

#[repr(C)]
pub struct wl80211_tx_header {
    _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wifi_mgmr_scan_params_t {
    pub ssid_length: u8,
    pub ssid_array: [u8; 32],
    pub bssid: [u8; 6],
    pub band: u8,
    pub duration: u8,
    pub channel_num: u8,
    pub channels: [u8; 42],
}

/// Matches SDK `wifi_mgmr_sta_connect_params_t` (wl80211/include/wifi_mgmr.h).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct wifi_mgmr_sta_connect_params_t {
    pub ssid: [u8; 33],
    pub key: [u8; 65],
    pub bssid_str: [u8; 19],
    pub akm_str: [u8; 5],
    pub freq1: u16,
    pub freq2: u16,
    pub pmf_cfg: u8,
    pub use_dhcp: u8,
    pub listen_interval: u16,
    pub scan_mode: u8,
    pub quick_connect: u8,
    pub timeout_ms: i32,
    pub wpa_flags: i32,
    pub duration: u16,
    pub probe_cnt: u16,
    pub auth_timeout: u8,
    pub eapol_1_timeout: u8,
    pub eapol_rem_timeout: u8,
}

impl wifi_mgmr_sta_connect_params_t {
    pub const fn zeroed() -> Self {
        Self {
            ssid: [0; 33],
            key: [0; 65],
            bssid_str: [0; 19],
            akm_str: [0; 5],
            freq1: 0,
            freq2: 0,
            pmf_cfg: 0,
            use_dhcp: 1,
            listen_interval: 0,
            scan_mode: 0,
            quick_connect: 0,
            timeout_ms: 15000,
            wpa_flags: 0,
            duration: 0,
            probe_cnt: 0,
            auth_timeout: 0,
            eapol_1_timeout: 0,
            eapol_rem_timeout: 0,
        }
    }
}

unsafe extern "C" {
    pub fn wifi_mgmr_sta_connect(params: *const wifi_mgmr_sta_connect_params_t) -> i32;
    pub fn wifi_mgmr_sta_disconnect() -> i32;
    pub fn wifi_mgmr_sta_scan(config: *const wifi_mgmr_scan_params_t) -> i32;
    pub fn wifi_mgmr_sta_state_get() -> i32;
    pub fn wifi_mgmr_sta_autoconnect_enable() -> i32;
    pub fn wifi_mgmr_sta_autoconnect_disable() -> i32;

    pub fn wl80211_mac_rx_free(rxhdr: *mut c_void);
    pub fn wl80211_mac_tx(
        vif_type: u8,
        desc: *mut wl80211_tx_header,
        flags: u32,
        seg: *mut iovec,
        seg_cnt: i32,
        txdone_cb: Option<unsafe extern "C" fn(*mut c_void, bool)>,
        opaque: *mut c_void,
    ) -> i32;
    pub fn wl80211_output_raw(
        vif_type: u8,
        buffer: *mut c_void,
        len: u16,
        flags: u32,
        cb: Option<unsafe extern "C" fn(*mut c_void, bool)>,
        opaque: *mut c_void,
    ) -> i32;
}

unsafe extern "C" {
    pub fn wifi_mgmr_init();
    pub fn wifi_mgmr_task_start() -> i32;
    pub fn _wifi_task_create();
    pub fn _fhost_init() -> i32;
    pub fn platform_chip_rf_init() -> i32;
    pub fn wifi_mgmr_set_ht40_enable(enable: u8) -> i32;
}


#[cfg(all(feature = "blobs", not(feature = "sdk-c")))]
unsafe extern "C" {
    pub fn intc_init();
    pub fn macif_fhost_init();
    pub fn net_init() -> i32;
    pub fn fhost_cntrl_init() -> i32;
    pub fn fhost_rx_init() -> i32;
    pub fn fhost_tx_init() -> i32;
    pub fn fhost_wpa_init() -> i32;
    pub fn fhost_cntrl_start() -> i32;
}

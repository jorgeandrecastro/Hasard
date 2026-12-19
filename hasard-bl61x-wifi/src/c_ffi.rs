//! FFI to the C bridge (hybrid mode). When the C bridge is not linked,
//! these are provided by Rust stubs in platform_shim/rtos_shim; in hybrid mode
//! the C object provides the real implementation.

#![allow(dead_code)]

#[allow(dead_code)]
unsafe extern "C" {
    pub fn hasard_c_wifi_init() -> i32;
    pub fn hasard_c_wifi_join(ssid: *const u8, ssid_len: u16, pass: *const u8, pass_len: u16) -> i32;
    pub fn hasard_c_wifi_disconnect() -> i32;
    pub fn hasard_c_wifi_is_connected() -> i32;
    pub fn hasard_c_wifi_last_event() -> u32;
    pub fn hasard_c_wifi_send_frame(frame: *const u8, len: u16) -> i32;
}

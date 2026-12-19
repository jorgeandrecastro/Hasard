//! Bridge for Bouffalo `wl80211` blob net symbols (no lwIP, no blob rewrite).
//!
//! The SDK normally links `wl80211/lwip.c` (lwIP netif). We provide the same
//! entry points and route Ethernet frames into a `hasard-net-driver-channel`.
//! Linked only in real blob integration builds (`feature=blobs`).

#![allow(non_camel_case_types, dead_code)]

use core::ffi::c_void;
use core::ptr;
use core::sync::atomic::{AtomicPtr, Ordering};

use hasard_net_driver_channel as ch;

static RX: AtomicPtr<()> = AtomicPtr::new(ptr::null_mut());

/// Install the RX runner used by `wl80211_tcpip_input`.
///
/// # Safety
/// Must be called once during init, before WiFi RX starts. The pointed runner
/// must remain valid for as long as WiFi RX may occur and must only be accessed
/// from the WiFi RX context.
pub unsafe fn install_rx_runner(rx: *mut ch::RxRunner<'static>) {
    RX.store(rx.cast(), Ordering::Release);
}

unsafe extern "C" {
    fn wl80211_mac_rx_free(rxhdr: *mut c_void);
}

#[repr(C)]
pub struct netif {
    _opaque: [u8; 0],
}
#[repr(C)]
pub struct pbuf {
    _opaque: [u8; 0],
}

pub type err_t = i8;
pub const ERR_IF: err_t = -11;

/// Called by blob/platform bring-up (normally creates lwIP netifs).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wl80211_lwip_init() -> i32 {
    0
}

/// Deliver an RX Ethernet frame to `hasard-net-async`.
///
/// Mirrors SDK `wl80211_tcpip_input` contract: takes ownership of `rxhdr` and
/// must eventually free it via `wl80211_mac_rx_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wl80211_tcpip_input(
    _vif_type: u8,
    rxhdr: *mut c_void,
    buf: *mut c_void,
    frm_len: u32,
    _status: u32,
) {
    let rx_ptr = RX.load(Ordering::Acquire).cast::<ch::RxRunner<'static>>();
    let Some(rx) = (unsafe { rx_ptr.as_mut() }) else {
        if !rxhdr.is_null() {
            unsafe { wl80211_mac_rx_free(rxhdr) };
        }
        return;
    };

    let len = frm_len as usize;
    if buf.is_null() || len == 0 {
        if !rxhdr.is_null() {
            unsafe { wl80211_mac_rx_free(rxhdr) };
        }
        return;
    }

    let Some(mut p) = rx.try_rx_buf() else {
        unsafe { wl80211_mac_rx_free(rxhdr) };
        return;
    };
    let cap = p.capacity();
    let n = core::cmp::min(len, cap);
    p.set_len(n);
    let src = unsafe { core::slice::from_raw_parts(buf as *const u8, n) };
    p[..n].copy_from_slice(src);
    unsafe { wl80211_mac_rx_free(rxhdr) };
    let _ = rx.try_rx(p);
}

/// TX hook placeholder (SDK lwIP netif output path). Real TX goes through
/// `wl80211_output_raw`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wl80211_output(_net_if: *mut netif, _buf: *mut pbuf) -> err_t {
    ERR_IF
}

/// Raw 802.11 frame TX entry point (SDK provides this in lwip.c; we don't use
/// lwIP). Bring-up stub: full TX requires building a macsw txdesc; wired
/// incrementally during hardware validation.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wl80211_output_raw(
    _vif_type: u8,
    _buffer: *mut c_void,
    _len: u16,
    _flags: u32,
    _cb: Option<unsafe extern "C" fn(*mut c_void, bool)>,
    _opaque: *mut c_void,
) -> i32 {
    -1
}

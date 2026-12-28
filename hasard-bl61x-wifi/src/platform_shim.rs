//! Platform shim symbols for BL616 WiFi blobs (bring-up, no FreeRTOS/lwIP).

#![allow(non_camel_case_types, dead_code, unused_variables)]

use core::ffi::c_void;
use core::ptr;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn platform_get_mac(mac: *mut u8) -> i32 {
    if mac.is_null() {
        return -1;
    }
    // TODO: read real MAC from eFuse/flash. Deterministic local-admin MAC for bring-up.
    let m = [0x02u8, 0x61, 0x6C, 0x00, 0x00, 0x01];
    unsafe { ptr::copy_nonoverlapping(m.as_ptr(), mac, 6) };
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn platform_get_random(buf: *mut u8, len: usize) -> i32 {
    if buf.is_null() {
        return -1;
    }
    let mut x = 0xA5A5_5A5Au32 ^ (len as u32);
    for i in 0..len {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        unsafe { *buf.add(i) = x as u8 };
    }
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn platform_post_event(_catalogue: i32, code: i32, _arg: u32) -> i32 {
    crate::control::on_event(code as u32);
    0
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn platform_post_event_u32(catalogue: i32, code: u32, arg: u32) -> i32 {
    platform_post_event(catalogue, code as i32, arg)
}



#[unsafe(no_mangle)]
pub static mut wl80211_rx_buf_mem: *mut c_void = ptr::null_mut();
#[unsafe(no_mangle)]
pub static mut wl80211_rx_buf_mem_len: u32 = 0;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn net_init() {}

#[cfg(not(feature = "sdk-c"))]
unsafe extern "C" {
    fn rtos_malloc(size: u32) -> *mut c_void;
    fn rtos_free(ptr: *mut c_void);
}
#[cfg(not(feature = "sdk-c"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wl80211_platform_malloc_wram(size: usize) -> *mut c_void {
    unsafe { rtos_malloc(size as u32) }
}
#[cfg(not(feature = "sdk-c"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wl80211_platform_free_wram(p: *mut c_void) {
    unsafe { rtos_free(p) }
}
#[cfg(feature = "sdk-c")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wl80211_platform_malloc_wram(size: usize) -> *mut c_void {
    unsafe { pvPortMalloc(size) }
}
#[cfg(feature = "sdk-c")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wl80211_platform_free_wram(p: *mut c_void) {
    unsafe { vPortFree(p) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn __assert_no_args(_file: *const u8, _line: i32, _func: *const u8) {
    loop {
        core::hint::spin_loop();
    }
}

#[cfg(not(feature = "sdk-c"))]
#[unsafe(no_mangle)]
pub static fhost_connect_priority: i32 = 25;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn printf(_fmt: *const u8, _args: ...) -> i32 {
    DBG_PRINTF.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
    0
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn snprintf(buf: *mut u8, size: usize, _fmt: *const u8, _args: ...) -> i32 {
    if !buf.is_null() && size > 0 {
        unsafe {
            *buf = 0;
        }
    }
    0
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn strchr(s: *const u8, c: i32) -> *mut u8 {
    if s.is_null() {
        return ptr::null_mut();
    }
    let mut p = s;
    unsafe {
        loop {
            let ch = *p;
            if ch as i32 == c {
                return p as *mut u8;
            }
            if ch == 0 {
                return ptr::null_mut();
            }
            p = p.add(1);
        }
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn strncmp(a: *const u8, b: *const u8, n: usize) -> i32 {
    for i in 0..n {
        let ca = unsafe { *a.add(i) } as i32;
        let cb = unsafe { *b.add(i) } as i32;
        if ca != cb || ca == 0 {
            return ca - cb;
        }
    }
    0
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn strtol(s: *const u8, _end: *mut *mut u8, _base: i32) -> i32 {
    if s.is_null() {
        return 0;
    }
    let mut p = s;
    let mut v: i32 = 0;
    unsafe {
        while *p >= b'0' && *p <= b'9' {
            v = v.saturating_mul(10).saturating_add((*p - b'0') as i32);
            p = p.add(1);
        }
    }
    v
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn eloop_event_commit_sync(
    _event: u32,
    _arg1: u32,
    _arg2: u32,
    _arg3: u32,
    _arg4: u32,
) -> i32 {
    0
}

/// Minimal async event stubs (SDK async_event layer). Real implementation needed
/// for full wifi_mgmr event dispatch on hardware.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn async_event_init(_wake: *mut c_void) {}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn async_post_event(_catalogue: i32, code: i32, _arg: u32) -> i32 {
    crate::control::on_event(code as u32);
    0
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn async_register_event_filter(_catalogue: i32, _cb: *mut c_void, _priv: *mut c_void) -> i32 { 0 }

// wifi_mgmr_set_ht40_enable provided by libfhost

#[unsafe(no_mangle)]
pub unsafe extern "C" fn strcmp(a: *const u8, b: *const u8) -> i32 {
    let mut i = 0usize;
    loop {
        let ca = unsafe { *a.add(i) } as i32;
        let cb = unsafe { *b.add(i) } as i32;
        if ca != cb || ca == 0 {
            return ca - cb;
        }
        i += 1;
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn strncpy(dst: *mut u8, src: *const u8, n: usize) -> *mut u8 {
    if dst.is_null() || src.is_null() {
        return dst;
    }
    let mut i = 0usize;
    while i < n {
        let c = unsafe { *src.add(i) };
        unsafe { *dst.add(i) = c };
        i += 1;
        if c == 0 {
            break;
        }
    }
    while i < n {
        unsafe { *dst.add(i) = 0 };
        i += 1;
    }
    dst
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn strlcpy(dst: *mut u8, src: *const u8, n: usize) -> usize {
    if dst.is_null() || src.is_null() || n == 0 {
        return 0;
    }
    let mut len = 0usize;
    unsafe {
        while *src.add(len) != 0 {
            len += 1;
        }
        let copy = core::cmp::min(len, n - 1);
        ptr::copy_nonoverlapping(src, dst, copy);
        *dst.add(copy) = 0;
    }
    len
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bsearch(
    _key: *const c_void,
    _base: *const c_void,
    _num: usize,
    _size: usize,
    _compar: Option<unsafe extern "C" fn(*const c_void, *const c_void) -> i32>,
) -> *mut c_void {
    ptr::null_mut()
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn strlen(s: *const u8) -> usize {
    if s.is_null() {
        return 0;
    }
    let mut n = 0usize;
    unsafe {
        while *s.add(n) != 0 {
            n += 1;
        }
    }
    n
}

// --- WiFi/platform stubs (bring-up) ---
#[cfg(not(feature = "sdk-c"))]
#[unsafe(no_mangle)]
pub static fhost_wifi_priority: i32 = 27;
#[cfg(not(feature = "sdk-c"))]
#[unsafe(no_mangle)]
pub static fhost_wpa_priority: i32 = 26;
#[cfg(not(feature = "sdk-c"))]
#[unsafe(no_mangle)]
pub static fhost_ipc_priority: i32 = 29;
#[cfg(not(feature = "sdk-c"))]
#[unsafe(no_mangle)]
pub static fhost_tx_priority: i32 = 29;
#[cfg(not(feature = "sdk-c"))]
#[unsafe(no_mangle)]
pub static fhost_rx_priority: i32 = 27;
#[cfg(not(feature = "sdk-c"))]
#[unsafe(no_mangle)]
pub static fhost_cntrl_priority: i32 = 27;
#[unsafe(no_mangle)]
pub static mut wpa_cbs: *mut c_void = ptr::null_mut();

#[cfg(not(feature = "sdk-c"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn platform_chip_rf_init() -> i32 {
    // WIP: real BL616 RF/platform init required (rfparam/board_rf/clock/PDS).
    0
}


// Minimal bflb_irq shim for WiFi blobs on native-rtos path (WIP).
pub static DBG_IRQ_ATTACH: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
pub static DBG_IRQ_ENABLE: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
pub static DBG_IRQ_LAST: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0xFFFF);
pub static DBG_PRINTF: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);

#[cfg(feature = "native-rtos")]
static mut IRQ_CBS: [Option<unsafe extern "C" fn(*mut c_void)>; 80] = [None; 80];
#[cfg(feature = "native-rtos")]
static mut IRQ_ARGS: [*mut c_void; 80] = [core::ptr::null_mut(); 80];
#[cfg(feature = "native-rtos")]
fn trampoline_for(line: usize) -> Option<unsafe extern "C" fn()> {
    unsafe extern "C" fn t24(){ if let Some(cb)=unsafe{IRQ_CBS[24]}{ unsafe{cb(IRQ_ARGS[24])} } }
    unsafe extern "C" fn t35(){ if let Some(cb)=unsafe{IRQ_CBS[35]}{ unsafe{cb(IRQ_ARGS[35])} } }
    unsafe extern "C" fn t70(){ if let Some(cb)=unsafe{IRQ_CBS[70]}{ unsafe{cb(IRQ_ARGS[70])} } }
    unsafe extern "C" fn t79(){ if let Some(cb)=unsafe{IRQ_CBS[79]}{ unsafe{cb(IRQ_ARGS[79])} } }
    match line { 24=>Some(t24),35=>Some(t35),70=>Some(t70),79=>Some(t79), _=>None }
}

#[cfg(feature = "native-rtos")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bflb_irq_attach(irq: i32, isr: Option<unsafe extern "C" fn(i32, *mut c_void)>, arg: *mut c_void) -> i32 {
    // SDK may pass IRQn (16+line). CLIC line in our port is 0..79.
    let raw = irq;
    let mut line = irq as usize;
    if line >= 16 && line < 16 + 80 { line -= 16; }
    DBG_IRQ_ATTACH.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
    DBG_IRQ_LAST.store(raw as u32, core::sync::atomic::Ordering::Relaxed);
    if line >= 80 { return -1; }
    unsafe {
        IRQ_ARGS[line] = arg;
        IRQ_CBS[line] = core::mem::transmute(isr);
        if let Some(t) = trampoline_for(line) { hasard_rtos::bind_irq(line, t, 1); }
    }
    0
}
#[cfg(feature = "native-rtos")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bflb_irq_enable(irq: i32) {
    DBG_IRQ_ENABLE.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
    let mut line = irq as usize; if line >= 16 && line < 16+80 { line -= 16; }
    hasard_rtos::enable_irq(line, true);
}
#[cfg(feature = "native-rtos")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bflb_irq_disable(irq: i32) { hasard_rtos::enable_irq(irq as usize, false); }
#[cfg(feature = "native-rtos")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bflb_irq_clear_pending(_irq: i32) {}

#[cfg(feature = "native-rtos")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _wifi_task_create() {
    // WIP: needs real PHY/RF bring-up + wifi_main/macsw task wiring. No-op avoids unresolved PHY link.
}
#[cfg(all(not(feature = "sdk-c"), not(feature = "native-rtos")))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _wifi_task_create() {}

#[cfg(all(not(feature = "sdk-c"), not(feature = "native-rtos")))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_task_resume() {}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_task_suspend() {}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn wl80211_post_event(code: u32, _arg: u32) { crate::control::on_event(code); }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wl80211_post_event_with_mac(code: u32, _arg: u32, _mac: *const u8) { crate::control::on_event(code); }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wl80211_printf(_fmt: *const u8, _args: ...) -> i32 { 0 }

#[unsafe(no_mangle)]
pub unsafe extern "C" fn net_al_ext_get_vif_ip(_vif_idx: i32, _ip: *mut u32, _mask: *mut u32, _gw: *mut u32) -> i32 { -1 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn net_al_ext_set_vif_ip(_vif_idx: i32, _ip: u32, _mask: u32, _gw: u32) -> i32 { 0 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn net_al_input(_p: *mut c_void, _vif: *mut c_void) -> i32 { 0 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn net_al_rx_resend() {}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn net_buf_tx_free(_buf: *mut c_void) {}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn net_if_add(_vif: *mut c_void, _mac: *const u8, _is_sta: bool) -> *mut c_void { core::ptr::dangling_mut() }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn net_if_get_name(_vif: *mut c_void) -> *const u8 { b"wl0\0".as_ptr() }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn net_if_remove(_vif: *mut c_void) {}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tcpip_init(_init: *mut c_void, _arg: *mut c_void) {}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn atoi(s: *const u8) -> i32 {
    if s.is_null() { return 0; }
    let mut p = s;
    let mut sign = 1i32;
    let mut v: i32 = 0;
    unsafe {
        while *p == b' ' || *p == b'\t' { p = p.add(1); }
        if *p == b'-' { sign = -1; p = p.add(1); } else if *p == b'+' { p = p.add(1); }
        while *p >= b'0' && *p <= b'9' { v = v.saturating_mul(10).saturating_add((*p - b'0') as i32); p = p.add(1); }
    }
    sign * v
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn strtok_r(_s: *mut u8, _delim: *const u8, _save: *mut *mut u8) -> *mut u8 { ptr::null_mut() }

#[unsafe(no_mangle)]
pub unsafe extern "C" fn net_al_ext_dhcp_connect(_vif_idx: i32) -> i32 { 0 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn net_al_ext_dhcp_disconnect(_vif_idx: i32) -> i32 { 0 }

#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_syslog(_prio: i32, _fmt: *const u8, _args: ...) {}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn platform_feature_index(_name: *const u8) -> i32 { -1 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn platform_coex_rf_ops_get() -> *mut c_void { ptr::null_mut() }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn platform_coex_spdt_debug_apply(_mode: i32) -> i32 { 0 }

#[unsafe(no_mangle)]
pub unsafe extern "C" fn srand(_seed: u32) {}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_verbosity_enabled() -> bool { false }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_verbosity_get() -> i32 { 0 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phy_get_version() -> u32 { 0 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phy_get_bw() -> u32 { 20 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phy_get_nss() -> u32 { 1 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phy_get_nrx() -> u32 { 1 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phy_ldpc_rx_supported() -> bool { false }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phy_vht_supported() -> bool { false }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phy_bfmee_supported() -> bool { false }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phy_bfmer_supported() -> bool { false }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phy_mu_mimo_rx_supported() -> bool { false }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phy_mu_mimo_tx_supported() -> bool { false }

#[unsafe(no_mangle)]
pub static mut wpa_supplicant_main: *mut c_void = ptr::null_mut();
#[unsafe(no_mangle)]
pub static mut wireless_config_update_country: *mut c_void = ptr::null_mut();
#[unsafe(no_mangle)]
pub static mut net_if_down_cb: *mut c_void = ptr::null_mut();
#[unsafe(no_mangle)]
pub static mut net_al_tx_do_sta_del: *mut c_void = ptr::null_mut();
#[unsafe(no_mangle)]
pub static mut net_al_tx_init: *mut c_void = ptr::null_mut();
#[unsafe(no_mangle)]
pub static mut net_al_tx_req: *mut c_void = ptr::null_mut();
#[unsafe(no_mangle)]
pub static mut fhost_rx_buf_mem: *mut c_void = ptr::null_mut();
#[unsafe(no_mangle)]
pub static mut fhost_rx_buf_mem_size: u32 = 0;
#[unsafe(no_mangle)]
pub static mut g_macsw_config_FHOST_RX_BUF_CNT: u32 = 8;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn abs(v: i32) -> i32 { if v < 0 { -v } else { v } }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn strrchr(s: *const u8, c: i32) -> *mut u8 {
    if s.is_null() { return ptr::null_mut(); }
    let mut p = s;
    let mut last: *mut u8 = ptr::null_mut();
    unsafe {
        loop {
            let ch = *p;
            if ch as i32 == c { last = p as *mut u8; }
            if ch == 0 { return last; }
            p = p.add(1);
        }
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn eloop_event_commit(_evt: u32, _arg: *mut c_void) -> i32 { 0 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn net_if_up_cb(_netif: *mut c_void) {}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phy_he_supported() -> bool { false }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wl_wlan_power_cfg_get() -> *mut c_void { ptr::null_mut() }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wpa_parse_wpa_ie(_wpa_ie: *const u8, _wpa_ie_len: usize, _data: *mut c_void) -> i32 { -1 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn net_al_ext_dhcp_disconnect_vif(_vif_idx: i32) -> i32 { 0 }

#[cfg(feature = "sdk-c")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_lock() {
    unsafe { core::arch::asm!("csrrc x0, mstatus, {mask}", mask = const 0x8) };
}
#[cfg(feature = "sdk-c")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_unlock() {
    unsafe { core::arch::asm!("csrrs x0, mstatus, {mask}", mask = const 0x8) };
}
#[cfg(feature = "sdk-c")]
unsafe extern "C" { fn pvPortMalloc(size: usize) -> *mut c_void; fn vPortFree(p: *mut c_void); }

#[cfg(feature = "sdk-c")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_malloc(size: u32) -> *mut c_void { unsafe { pvPortMalloc(size as usize) } }
#[cfg(feature = "sdk-c")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_calloc(n: u32, size: u32) -> *mut c_void {
    let total = (n as usize).saturating_mul(size as usize);
    let p = unsafe { pvPortMalloc(total) };
    if !p.is_null() { unsafe { core::ptr::write_bytes(p as *mut u8, 0, total); } }
    p
}
#[cfg(feature = "sdk-c")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_free(p: *mut c_void) { unsafe { vPortFree(p) } }
#[cfg(feature = "sdk-c")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_timeouts_init() {}
#[cfg(feature = "sdk-c")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_timeouts_start(_delay_ms: u32, _cb: Option<unsafe extern "C" fn(*mut c_void)>, _arg: *mut c_void) -> i32 { 0 }
#[cfg(feature = "sdk-c")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn malloc(size: usize) -> *mut c_void { unsafe { pvPortMalloc(size) } }
#[cfg(feature = "sdk-c")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn free(p: *mut c_void) { unsafe { vPortFree(p) } }
#[cfg(feature = "sdk-c")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn calloc(n: usize, size: usize) -> *mut c_void {
    let total = n.saturating_mul(size);
    let p = unsafe { pvPortMalloc(total) };
    if !p.is_null() { unsafe { core::ptr::write_bytes(p as *mut u8, 0, total); } }
    p
}
#[cfg(feature = "sdk-c")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_task_resume() {}
#[cfg(all(feature = "sdk-c", not(feature = "native-rtos")))]
unsafe extern "C" {
    fn macsw_init();
}

// duplicate removed
#[cfg(feature = "sdk-c")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _wifi_task_create() {}

#[cfg(not(feature = "sdk-c"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_trace_mem(_tag: *const u8, _ptr: *mut c_void, _size: u32) {}



#[cfg(feature = "sdk-c")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_delay_msec(ms: u32) {
    // crude busy wait; real delay comes from FreeRTOS vTaskDelay when scheduler runs
    let loops = ms.saturating_mul(1000);
    for _ in 0..loops { core::hint::spin_loop(); }
}


pub fn dbg_irq_attach() -> u32 { DBG_IRQ_ATTACH.load(core::sync::atomic::Ordering::Relaxed) }
pub fn dbg_irq_last() -> u32 { DBG_IRQ_LAST.load(core::sync::atomic::Ordering::Relaxed) }
pub fn dbg_irq_enable() -> u32 { DBG_IRQ_ENABLE.load(core::sync::atomic::Ordering::Relaxed) }
pub fn dbg_printf() -> u32 { DBG_PRINTF.load(core::sync::atomic::Ordering::Relaxed) }

// WIP stubs for unresolved macsw PHY ISR symbols (real PHY lib not linked in this build).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phy_mdm_isr() {}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phy_rc_isr() {}

// WIP PHY stubs (native-rtos bring-up without PHY blob). Return safe defaults.
#[cfg(all(feature = "blobs", not(feature = "sdk-c")))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phy_get_channel() -> i32 { 0 }
#[cfg(all(feature = "blobs", not(feature = "sdk-c")))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phy_get_ntx() -> u8 { 1 }
#[cfg(all(feature = "blobs", not(feature = "sdk-c")))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phy_get_antenna_set() -> u8 { 0 }
#[cfg(all(feature = "blobs", not(feature = "sdk-c")))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phy_get_mac_freq() -> u32 { 0 }

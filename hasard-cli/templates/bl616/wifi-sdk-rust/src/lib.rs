#![no_std]
//! BL616 WiFi v1 (HW-validated): Rust app running on Bouffalo SDK FreeRTOS/lwIP runtime.
//! 1 card + 1 SSD1306. FreeRTOS is the sole scheduler.

mod app;

use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop { core::hint::spin_loop(); }
}

static GOT_IP: AtomicBool = AtomicBool::new(false);
static IP: AtomicU32 = AtomicU32::new(0);
static GW: AtomicU32 = AtomicU32::new(0);
static MASK: AtomicU32 = AtomicU32::new(0);
static LAST_EVENT: AtomicU32 = AtomicU32::new(u32::MAX);

pub fn wifi_status() -> (bool, u32) { (GOT_IP.load(Ordering::Acquire), IP.load(Ordering::Relaxed)) }
pub fn wifi_net() -> (u32, u32, u32) { (IP.load(Ordering::Relaxed), GW.load(Ordering::Relaxed), MASK.load(Ordering::Relaxed)) }
pub fn last_wifi_event() -> u32 { LAST_EVENT.load(Ordering::Relaxed) }

#[unsafe(no_mangle)]
pub extern "C" fn hasard_rust_on_got_ip(ip: u32, gw: u32, mask: u32) {
    IP.store(ip, Ordering::Relaxed); GW.store(gw, Ordering::Relaxed); MASK.store(mask, Ordering::Relaxed);
    GOT_IP.store(true, Ordering::Release);
}

#[unsafe(no_mangle)]
pub extern "C" fn hasard_rust_on_wifi_event(code: u32) {
    LAST_EVENT.store(code, Ordering::Relaxed);
    // code 7 = disconnect
    if code == 7 { GOT_IP.store(false, Ordering::Release); }
}

#[unsafe(no_mangle)]
pub extern "C" fn hasard_rust_main(_arg: *mut core::ffi::c_void) {
    app::main();
}

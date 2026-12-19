#![no_std]
#![allow(async_fn_in_trait)]

//! Hasard BL61x WiFi driver (WIP, real hardware validation required).
//!
//! Uses Bouffalo proprietary prebuilt WiFi blobs (no reimplementation of
//! wl80211/macsw/fhost). Provides an Embassy-style async interface:
//! - [`Control`] for scan/join/disconnect
//! - [`Runner`] pumped in an executor task
//! - [`new`] returns a `hasard-net-driver-channel` device + control + runner
//!
//! Build with `--features blobs` and link proprietary blobs from the Bouffalo SDK
//! (`BL_SDK_BASE` / `BL_SDK_LIBS`).

#[cfg(feature = "blobs")]
mod lwip_shim;
#[cfg(feature = "blobs")]
mod platform_shim;
pub mod raw;
#[cfg(all(feature = "blobs", not(feature = "sdk-c")))]
mod rtos_shim;
mod control;
mod runner;
pub mod c_ffi;

pub use control::{Control, Error as ControlError};
pub use runner::Runner;

use hasard_net_driver_channel as ch;

pub type NetDriver<'a> = ch::Device<'a>;
pub use ch::driver::HardwareAddress;

pub struct State<const N_RX: usize, const N_TX: usize> {
    ch: ch::State<N_RX, N_TX>,
}

impl<const N_RX: usize, const N_TX: usize> State<N_RX, N_TX> {
    pub const fn new() -> Self {
        Self { ch: ch::State::new() }
    }
}

/// Create the WiFi driver stack (device/control/runner).
///
/// `mac` must be a 6-byte MAC address.
pub fn new<'a, const N_RX: usize, const N_TX: usize>(
    state: &'a mut State<N_RX, N_TX>,
    mac: [u8; 6],
) -> (NetDriver<'a>, Control<'a>, Runner<'a>) {
    let (runner_ch, device) = ch::new(&mut state.ch, ch::driver::HardwareAddress::Ethernet(mac), 1514);
    let state_ch = runner_ch.state_runner();
    (
        device,
        Control::new(state_ch),
        Runner { ch: runner_ch },
    )
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum InitError {
    RfInitFailed,
    FhostInitFailed,
    MgmrInitFailed,
    NotSupportedWithoutBlobs,
}

/// Minimal WiFi bring-up (bring-up/WIP).
///
/// This is NOT the full SDK SYSINIT sequence. It does the basic calls needed by
/// the blobs (`platform_chip_rf_init`, `_wifi_task_create`, `_fhost_init`,
/// `wifi_mgmr_init`). On real hardware this may need to be replaced/extended
/// with the chip-specific platform init (clock, IRQs, DMA pools, fw loading).
///
/// Safe to call only once.
#[cfg(all(feature = "blobs", not(feature = "sdk-c")))]
pub fn init_minimal() -> Result<(), InitError> {
    unsafe {
        if raw::platform_chip_rf_init() != 0 {
            return Err(InitError::RfInitFailed);
        }
        raw::_wifi_task_create();
        if raw::_fhost_init() != 0 {
            return Err(InitError::FhostInitFailed);
        }
        raw::wifi_mgmr_init();
    }
    // Manager task start is best-effort in bring-up; some builds start it inside mgmr init.
    unsafe {
        let _ = raw::wifi_mgmr_task_start();
    }
    Ok(())
}

#[cfg(feature = "sdk-c")]
pub fn init_minimal() -> Result<(), InitError> {
    let rc = unsafe { c_ffi::hasard_c_wifi_init() };
    if rc == 0 { Ok(()) } else { Err(InitError::NotSupportedWithoutBlobs) }
}

#[cfg(not(feature = "blobs"))]
pub fn init_minimal() -> Result<(), InitError> {
    Err(InitError::NotSupportedWithoutBlobs)
}

/// Stepwise bring-up for hardware debugging (WIP).
#[cfg(feature = "blobs")]
pub fn init_step_rf() -> Result<(), InitError> {
    unsafe { if raw::platform_chip_rf_init() != 0 { return Err(InitError::RfInitFailed); } }
    Ok(())
}
#[cfg(feature = "blobs")]
pub fn init_step_wifi_task() { unsafe { raw::_wifi_task_create(); } }
#[cfg(feature = "blobs")]
pub fn init_step_fhost() -> Result<(), InitError> {
    unsafe { if raw::_fhost_init() != 0 { return Err(InitError::FhostInitFailed); } }
    Ok(())
}
#[cfg(feature = "blobs")]
pub fn init_step_mgmr() -> Result<(), InitError> {
    unsafe { raw::wifi_mgmr_init(); let _ = raw::wifi_mgmr_task_start(); }
    Ok(())
}

use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use hasard_net_driver_channel as ch;

use crate::raw;

static CONNECTED: AtomicBool = AtomicBool::new(false);
static LAST_EVENT: AtomicU32 = AtomicU32::new(0);

pub(crate) fn on_event(code: u32) {
    LAST_EVENT.store(code, Ordering::Relaxed);
    // SDK wifi_mgmr event codes (subset; validated during bring-up):
    // 7=connected, 8=disconnected, 19=gotip/up indicator in some builds.
    match code {
        7 | 19 => CONNECTED.store(true, Ordering::Relaxed),
        8 | 9 | 18 => CONNECTED.store(false, Ordering::Relaxed),
        _ => {}
    }
}

pub fn is_connected() -> bool {
    CONNECTED.load(Ordering::Relaxed)
}
pub fn last_event() -> u32 {
    LAST_EVENT.load(Ordering::Relaxed)
}

pub struct Control<'a> {
    pub(crate) state_ch: ch::StateRunner<'a>,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Error {
    NotInitialized,
    ConnectFailed,
    Timeout,
}

impl<'a> Control<'a> {
    pub fn new(state_ch: ch::StateRunner<'a>) -> Self { Self { state_ch } }

    pub async fn join_open(&mut self, ssid: &str) -> Result<(), Error> {
        self.join_inner(ssid, None).await
    }

    pub async fn join(&mut self, ssid: &str, password: &str) -> Result<(), Error> {
        self.join_inner(ssid, Some(password)).await
    }

    async fn join_inner(&mut self, ssid: &str, password: Option<&str>) -> Result<(), Error> {
        self.state_ch
            .set_link_state(ch::driver::LinkState::Down);
        let mut params = raw::wifi_mgmr_sta_connect_params_t::zeroed();

        copy_cstr(&mut params.ssid, ssid.as_bytes());
        if let Some(pass) = password {
            copy_cstr(&mut params.key, pass.as_bytes());
            // common SDK value; actual accepted values depend on build.
            copy_cstr(&mut params.akm_str, b"WPA2");
        } else {
            copy_cstr(&mut params.akm_str, b"OPEN");
        }

        let rc = unsafe { raw::wifi_mgmr_sta_connect(&params as *const _) };
        if rc != 0 {
            return Err(Error::ConnectFailed);
        }
        // Link state becomes Up when platform_post_event reports connect/gotip.
        Ok(())
    }

    pub fn disconnect(&mut self) {
        unsafe {
            let _ = raw::wifi_mgmr_sta_disconnect();
        }
        CONNECTED.store(false, Ordering::Relaxed);
        self.state_ch
            .set_link_state(ch::driver::LinkState::Down);
    }

    pub fn poll_link(&mut self) {
        let up = is_connected();
        self.state_ch.set_link_state(if up {
            ch::driver::LinkState::Up
        } else {
            ch::driver::LinkState::Down
        });
    }

    pub fn is_connected(&self) -> bool {
        is_connected()
    }

    pub fn last_event(&self) -> u32 {
        last_event()
    }
}

fn copy_cstr(dst: &mut [u8], src: &[u8]) {
    let n = core::cmp::min(src.len(), dst.len().saturating_sub(1));
    dst[..n].copy_from_slice(&src[..n]);
    dst[n] = 0;
}

use hasard_net_driver_channel as ch;
use hasard_net_driver_channel::driver::LinkState;

/// Runner (WIP).
///
/// Embassy-style split: `Control` drives the control plane, `Runner` pumps
/// frames/events. The BL61x backend bridges Bouffalo WiFi blobs to this channel
/// (no blob rewrite).
pub struct Runner<'a> {
    pub(crate) ch: ch::Runner<'a>,
}

impl<'a> Runner<'a> {
    pub(crate) fn new(ch: ch::Runner<'a>) -> Self {
        Self { ch }
    }

    /// Set link state (temporary helper until blob event bridge exists).
    pub fn set_link_state(&mut self, state: LinkState) {
        self.ch.set_link_state(state);
    }

    /// Split into state/rx/tx runners.
    pub fn split(self) -> (ch::StateRunner<'a>, ch::RxRunner<'a>, ch::TxRunner<'a>) {
        self.ch.split()
    }

    /// Run the network pump.
    ///
    /// - RX: frames arrive via `wl80211_tcpip_input` (lwip_shim) into the RX queue.
    /// - TX: frames from `hasard-net-async` are sent with `wl80211_output_raw`.
    ///
    /// # Safety (blob build)
    /// Must run on BL61x with WiFi blobs/platform initialized.
    pub async fn run(self) -> ! {
        let (_state, mut rx, mut tx) = self.ch.split();
        #[cfg(feature = "blobs")]
        unsafe {
            // Safety: `rx` lives for this never-returning function. The shim stores
            // a raw pointer used only from the WiFi RX callback context.
            let p: *mut ch::RxRunner<'a> = &mut rx;
            crate::lwip_shim::install_rx_runner(p.cast());
        }
        loop {
            let buf = tx.tx().await;
            #[cfg(feature = "blobs")]
            unsafe {
                let _ = crate::raw::wl80211_output_raw(
                    0, // WL80211_VIF_STA
                    buf.as_ptr() as *mut core::ffi::c_void,
                    buf.len() as u16,
                    0,
                    None,
                    core::ptr::null_mut(),
                );
            }
            #[cfg(not(feature = "blobs"))]
            {
                let _ = buf;
            }
            let _ = &mut rx;
        }
    }
}

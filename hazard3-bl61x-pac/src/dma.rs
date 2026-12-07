#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    interrupt_state: InterruptState,
    terminate_state: TerminateState,
    terminate_clear: TerminateClear,
    error_state: ErrorState,
    error_clear: ErrorClear,
    terminate_state_raw: TerminateStateRaw,
    error_state_raw: ErrorStateRaw,
    channel_state: ChannelState,
    burst_request: BurstRequest,
    single_request: SingleRequest,
    last_burst_request: LastBurstRequest,
    last_single_request: LastSingleRequest,
    config: Config,
    synchronize: Synchronize,
}
impl RegisterBlock {
    #[doc = "0x00 - ??"]
    #[inline(always)]
    pub const fn interrupt_state(&self) -> &InterruptState {
        &self.interrupt_state
    }
    #[doc = "0x04 - ??"]
    #[inline(always)]
    pub const fn terminate_state(&self) -> &TerminateState {
        &self.terminate_state
    }
    #[doc = "0x08 - ??"]
    #[inline(always)]
    pub const fn terminate_clear(&self) -> &TerminateClear {
        &self.terminate_clear
    }
    #[doc = "0x0c - ??"]
    #[inline(always)]
    pub const fn error_state(&self) -> &ErrorState {
        &self.error_state
    }
    #[doc = "0x10 - ??"]
    #[inline(always)]
    pub const fn error_clear(&self) -> &ErrorClear {
        &self.error_clear
    }
    #[doc = "0x14 - ??"]
    #[inline(always)]
    pub const fn terminate_state_raw(&self) -> &TerminateStateRaw {
        &self.terminate_state_raw
    }
    #[doc = "0x18 - ??"]
    #[inline(always)]
    pub const fn error_state_raw(&self) -> &ErrorStateRaw {
        &self.error_state_raw
    }
    #[doc = "0x1c - ??"]
    #[inline(always)]
    pub const fn channel_state(&self) -> &ChannelState {
        &self.channel_state
    }
    #[doc = "0x20 - ??"]
    #[inline(always)]
    pub const fn burst_request(&self) -> &BurstRequest {
        &self.burst_request
    }
    #[doc = "0x24 - ??"]
    #[inline(always)]
    pub const fn single_request(&self) -> &SingleRequest {
        &self.single_request
    }
    #[doc = "0x28 - ??"]
    #[inline(always)]
    pub const fn last_burst_request(&self) -> &LastBurstRequest {
        &self.last_burst_request
    }
    #[doc = "0x2c - ??"]
    #[inline(always)]
    pub const fn last_single_request(&self) -> &LastSingleRequest {
        &self.last_single_request
    }
    #[doc = "0x30 - ??"]
    #[inline(always)]
    pub const fn config(&self) -> &Config {
        &self.config
    }
    #[doc = "0x34 - ??"]
    #[inline(always)]
    pub const fn synchronize(&self) -> &Synchronize {
        &self.synchronize
    }
}
#[doc = "interrupt_state (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`interrupt_state::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`interrupt_state::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@interrupt_state`] module"]
#[doc(alias = "interrupt_state")]
pub type InterruptState = crate::Reg<interrupt_state::InterruptStateSpec>;
#[doc = "??"]
pub mod interrupt_state;
#[doc = "terminate_state (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`terminate_state::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`terminate_state::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@terminate_state`] module"]
#[doc(alias = "terminate_state")]
pub type TerminateState = crate::Reg<terminate_state::TerminateStateSpec>;
#[doc = "??"]
pub mod terminate_state;
#[doc = "terminate_clear (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`terminate_clear::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`terminate_clear::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@terminate_clear`] module"]
#[doc(alias = "terminate_clear")]
pub type TerminateClear = crate::Reg<terminate_clear::TerminateClearSpec>;
#[doc = "??"]
pub mod terminate_clear;
#[doc = "error_state (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`error_state::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`error_state::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@error_state`] module"]
#[doc(alias = "error_state")]
pub type ErrorState = crate::Reg<error_state::ErrorStateSpec>;
#[doc = "??"]
pub mod error_state;
#[doc = "error_clear (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`error_clear::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`error_clear::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@error_clear`] module"]
#[doc(alias = "error_clear")]
pub type ErrorClear = crate::Reg<error_clear::ErrorClearSpec>;
#[doc = "??"]
pub mod error_clear;
#[doc = "terminate_state_raw (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`terminate_state_raw::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`terminate_state_raw::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@terminate_state_raw`] module"]
#[doc(alias = "terminate_state_raw")]
pub type TerminateStateRaw = crate::Reg<terminate_state_raw::TerminateStateRawSpec>;
#[doc = "??"]
pub mod terminate_state_raw;
#[doc = "error_state_raw (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`error_state_raw::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`error_state_raw::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@error_state_raw`] module"]
#[doc(alias = "error_state_raw")]
pub type ErrorStateRaw = crate::Reg<error_state_raw::ErrorStateRawSpec>;
#[doc = "??"]
pub mod error_state_raw;
#[doc = "channel_state (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`channel_state::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`channel_state::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@channel_state`] module"]
#[doc(alias = "channel_state")]
pub type ChannelState = crate::Reg<channel_state::ChannelStateSpec>;
#[doc = "??"]
pub mod channel_state;
#[doc = "burst_request (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`burst_request::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`burst_request::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@burst_request`] module"]
#[doc(alias = "burst_request")]
pub type BurstRequest = crate::Reg<burst_request::BurstRequestSpec>;
#[doc = "??"]
pub mod burst_request;
#[doc = "single_request (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`single_request::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`single_request::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@single_request`] module"]
#[doc(alias = "single_request")]
pub type SingleRequest = crate::Reg<single_request::SingleRequestSpec>;
#[doc = "??"]
pub mod single_request;
#[doc = "last_burst_request (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`last_burst_request::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`last_burst_request::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@last_burst_request`] module"]
#[doc(alias = "last_burst_request")]
pub type LastBurstRequest = crate::Reg<last_burst_request::LastBurstRequestSpec>;
#[doc = "??"]
pub mod last_burst_request;
#[doc = "last_single_request (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`last_single_request::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`last_single_request::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@last_single_request`] module"]
#[doc(alias = "last_single_request")]
pub type LastSingleRequest = crate::Reg<last_single_request::LastSingleRequestSpec>;
#[doc = "??"]
pub mod last_single_request;
#[doc = "config (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@config`] module"]
#[doc(alias = "config")]
pub type Config = crate::Reg<config::ConfigSpec>;
#[doc = "??"]
pub mod config;
#[doc = "synchronize (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`synchronize::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`synchronize::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@synchronize`] module"]
#[doc(alias = "synchronize")]
pub type Synchronize = crate::Reg<synchronize::SynchronizeSpec>;
#[doc = "??"]
pub mod synchronize;

#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    clock: Clock,
    state: State,
    volume_0: Volume0,
    volume_1: Volume1,
    zero_signal: ZeroSignal,
    config: Config,
    _reserved6: [u8; 0x74],
    fifo_control: FifoControl,
    fifo_state: FifoState,
    fifo_data: FifoData,
}
impl RegisterBlock {
    #[doc = "0x00 - Clock control register"]
    #[inline(always)]
    pub const fn clock(&self) -> &Clock {
        &self.clock
    }
    #[doc = "0x04 - Peripheral state register"]
    #[inline(always)]
    pub const fn state(&self) -> &State {
        &self.state
    }
    #[doc = "0x08 - Volume control register 0"]
    #[inline(always)]
    pub const fn volume_0(&self) -> &Volume0 {
        &self.volume_0
    }
    #[doc = "0x0c - Volume control register 1"]
    #[inline(always)]
    pub const fn volume_1(&self) -> &Volume1 {
        &self.volume_1
    }
    #[doc = "0x10 - Zero signal detection"]
    #[inline(always)]
    pub const fn zero_signal(&self) -> &ZeroSignal {
        &self.zero_signal
    }
    #[doc = "0x14 - Delta-Sigma and mixer control"]
    #[inline(always)]
    pub const fn config(&self) -> &Config {
        &self.config
    }
    #[doc = "0x8c - Controls audio output FIFO"]
    #[inline(always)]
    pub const fn fifo_control(&self) -> &FifoControl {
        &self.fifo_control
    }
    #[doc = "0x90 - Gets states of audio output FIFO"]
    #[inline(always)]
    pub const fn fifo_state(&self) -> &FifoState {
        &self.fifo_state
    }
    #[doc = "0x94 - Writes data into audio output FIFO"]
    #[inline(always)]
    pub const fn fifo_data(&self) -> &FifoData {
        &self.fifo_data
    }
}
#[doc = "clock (rw) register accessor: Clock control register\n\nYou can [`read`](crate::Reg::read) this register and get [`clock::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`clock::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@clock`] module"]
#[doc(alias = "clock")]
pub type Clock = crate::Reg<clock::ClockSpec>;
#[doc = "Clock control register"]
pub mod clock;
#[doc = "state (rw) register accessor: Peripheral state register\n\nYou can [`read`](crate::Reg::read) this register and get [`state::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`state::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@state`] module"]
#[doc(alias = "state")]
pub type State = crate::Reg<state::StateSpec>;
#[doc = "Peripheral state register"]
pub mod state;
#[doc = "volume_0 (rw) register accessor: Volume control register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`volume_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`volume_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@volume_0`] module"]
#[doc(alias = "volume_0")]
pub type Volume0 = crate::Reg<volume_0::Volume0Spec>;
#[doc = "Volume control register 0"]
pub mod volume_0;
#[doc = "volume_1 (rw) register accessor: Volume control register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`volume_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`volume_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@volume_1`] module"]
#[doc(alias = "volume_1")]
pub type Volume1 = crate::Reg<volume_1::Volume1Spec>;
#[doc = "Volume control register 1"]
pub mod volume_1;
#[doc = "zero_signal (rw) register accessor: Zero signal detection\n\nYou can [`read`](crate::Reg::read) this register and get [`zero_signal::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`zero_signal::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@zero_signal`] module"]
#[doc(alias = "zero_signal")]
pub type ZeroSignal = crate::Reg<zero_signal::ZeroSignalSpec>;
#[doc = "Zero signal detection"]
pub mod zero_signal;
#[doc = "config (rw) register accessor: Delta-Sigma and mixer control\n\nYou can [`read`](crate::Reg::read) this register and get [`config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@config`] module"]
#[doc(alias = "config")]
pub type Config = crate::Reg<config::ConfigSpec>;
#[doc = "Delta-Sigma and mixer control"]
pub mod config;
#[doc = "fifo_control (rw) register accessor: Controls audio output FIFO\n\nYou can [`read`](crate::Reg::read) this register and get [`fifo_control::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fifo_control::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fifo_control`] module"]
#[doc(alias = "fifo_control")]
pub type FifoControl = crate::Reg<fifo_control::FifoControlSpec>;
#[doc = "Controls audio output FIFO"]
pub mod fifo_control;
#[doc = "fifo_state (rw) register accessor: Gets states of audio output FIFO\n\nYou can [`read`](crate::Reg::read) this register and get [`fifo_state::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fifo_state::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fifo_state`] module"]
#[doc(alias = "fifo_state")]
pub type FifoState = crate::Reg<fifo_state::FifoStateSpec>;
#[doc = "Gets states of audio output FIFO"]
pub mod fifo_state;
#[doc = "fifo_data (rw) register accessor: Writes data into audio output FIFO\n\nYou can [`read`](crate::Reg::read) this register and get [`fifo_data::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fifo_data::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fifo_data`] module"]
#[doc(alias = "fifo_data")]
pub type FifoData = crate::Reg<fifo_data::FifoDataSpec>;
#[doc = "Writes data into audio output FIFO"]
pub mod fifo_data;

#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    config0: Config0,
    config1: Config1,
    config2: Config2,
    state: State,
    data: Data,
    config5: Config5,
    config6: Config6,
}
impl RegisterBlock {
    #[doc = "0x00 - config0 register"]
    #[inline(always)]
    pub const fn config0(&self) -> &Config0 {
        &self.config0
    }
    #[doc = "0x04 - config1 register"]
    #[inline(always)]
    pub const fn config1(&self) -> &Config1 {
        &self.config1
    }
    #[doc = "0x08 - config2 register"]
    #[inline(always)]
    pub const fn config2(&self) -> &Config2 {
        &self.config2
    }
    #[doc = "0x0c - state register"]
    #[inline(always)]
    pub const fn state(&self) -> &State {
        &self.state
    }
    #[doc = "0x10 - data register"]
    #[inline(always)]
    pub const fn data(&self) -> &Data {
        &self.data
    }
    #[doc = "0x14 - config5 register"]
    #[inline(always)]
    pub const fn config5(&self) -> &Config5 {
        &self.config5
    }
    #[doc = "0x18 - config6 register"]
    #[inline(always)]
    pub const fn config6(&self) -> &Config6 {
        &self.config6
    }
}
#[doc = "config0 (rw) register accessor: config0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`config0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`config0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@config0`] module"]
#[doc(alias = "config0")]
pub type Config0 = crate::Reg<config0::Config0Spec>;
#[doc = "config0 register"]
pub mod config0;
#[doc = "config1 (rw) register accessor: config1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`config1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`config1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@config1`] module"]
#[doc(alias = "config1")]
pub type Config1 = crate::Reg<config1::Config1Spec>;
#[doc = "config1 register"]
pub mod config1;
#[doc = "config2 (rw) register accessor: config2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`config2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`config2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@config2`] module"]
#[doc(alias = "config2")]
pub type Config2 = crate::Reg<config2::Config2Spec>;
#[doc = "config2 register"]
pub mod config2;
#[doc = "state (rw) register accessor: state register\n\nYou can [`read`](crate::Reg::read) this register and get [`state::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`state::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@state`] module"]
#[doc(alias = "state")]
pub type State = crate::Reg<state::StateSpec>;
#[doc = "state register"]
pub mod state;
#[doc = "data (rw) register accessor: data register\n\nYou can [`read`](crate::Reg::read) this register and get [`data::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@data`] module"]
#[doc(alias = "data")]
pub type Data = crate::Reg<data::DataSpec>;
#[doc = "data register"]
pub mod data;
#[doc = "config5 (rw) register accessor: config5 register\n\nYou can [`read`](crate::Reg::read) this register and get [`config5::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`config5::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@config5`] module"]
#[doc(alias = "config5")]
pub type Config5 = crate::Reg<config5::Config5Spec>;
#[doc = "config5 register"]
pub mod config5;
#[doc = "config6 (rw) register accessor: config6 register\n\nYou can [`read`](crate::Reg::read) this register and get [`config6::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`config6::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@config6`] module"]
#[doc(alias = "config6")]
pub type Config6 = crate::Reg<config6::Config6Spec>;
#[doc = "config6 register"]
pub mod config6;

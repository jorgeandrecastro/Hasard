#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    config: Config,
    enable: Enable,
    second_value: SecondValue,
    _31_25us_value: _31_25usValue,
}
impl RegisterBlock {
    #[doc = "0x00 - config register"]
    #[inline(always)]
    pub const fn config(&self) -> &Config {
        &self.config
    }
    #[doc = "0x04 - enable register"]
    #[inline(always)]
    pub const fn enable(&self) -> &Enable {
        &self.enable
    }
    #[doc = "0x08 - second_value register"]
    #[inline(always)]
    pub const fn second_value(&self) -> &SecondValue {
        &self.second_value
    }
    #[doc = "0x0c - 31_25us_value register"]
    #[inline(always)]
    pub const fn _31_25us_value(&self) -> &_31_25usValue {
        &self._31_25us_value
    }
}
#[doc = "config (rw) register accessor: config register\n\nYou can [`read`](crate::Reg::read) this register and get [`config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@config`] module"]
#[doc(alias = "config")]
pub type Config = crate::Reg<config::ConfigSpec>;
#[doc = "config register"]
pub mod config;
#[doc = "enable (rw) register accessor: enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`enable::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`enable::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@enable`] module"]
#[doc(alias = "enable")]
pub type Enable = crate::Reg<enable::EnableSpec>;
#[doc = "enable register"]
pub mod enable;
#[doc = "second_value (rw) register accessor: second_value register\n\nYou can [`read`](crate::Reg::read) this register and get [`second_value::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`second_value::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@second_value`] module"]
#[doc(alias = "second_value")]
pub type SecondValue = crate::Reg<second_value::SecondValueSpec>;
#[doc = "second_value register"]
pub mod second_value;
#[doc = "31_25us_value (rw) register accessor: 31_25us_value register\n\nYou can [`read`](crate::Reg::read) this register and get [`_31_25us_value::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`_31_25us_value::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@_31_25us_value`] module"]
#[doc(alias = "31_25us_value")]
pub type _31_25usValue = crate::Reg<_31_25us_value::_31_25usValueSpec>;
#[doc = "31_25us_value register"]
pub mod _31_25us_value;

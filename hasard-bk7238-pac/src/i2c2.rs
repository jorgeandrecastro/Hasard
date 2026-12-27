#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    config: Config,
    sta: Sta,
    dat: Dat,
}
impl RegisterBlock {
    #[doc = "0x00 - config register"]
    #[inline(always)]
    pub const fn config(&self) -> &Config {
        &self.config
    }
    #[doc = "0x04 - sta register"]
    #[inline(always)]
    pub const fn sta(&self) -> &Sta {
        &self.sta
    }
    #[doc = "0x08 - dat register"]
    #[inline(always)]
    pub const fn dat(&self) -> &Dat {
        &self.dat
    }
}
#[doc = "config (rw) register accessor: config register\n\nYou can [`read`](crate::Reg::read) this register and get [`config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@config`] module"]
#[doc(alias = "config")]
pub type Config = crate::Reg<config::ConfigSpec>;
#[doc = "config register"]
pub mod config;
#[doc = "sta (rw) register accessor: sta register\n\nYou can [`read`](crate::Reg::read) this register and get [`sta::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sta::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sta`] module"]
#[doc(alias = "sta")]
pub type Sta = crate::Reg<sta::StaSpec>;
#[doc = "sta register"]
pub mod sta;
#[doc = "dat (rw) register accessor: dat register\n\nYou can [`read`](crate::Reg::read) this register and get [`dat::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dat::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dat`] module"]
#[doc(alias = "dat")]
pub type Dat = crate::Reg<dat::DatSpec>;
#[doc = "dat register"]
pub mod dat;

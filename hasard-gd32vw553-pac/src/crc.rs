#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    data: Data,
    fdata: Fdata,
    ctl: Ctl,
}
impl RegisterBlock {
    #[doc = "0x00 - < CRC data register"]
    #[inline(always)]
    pub const fn data(&self) -> &Data {
        &self.data
    }
    #[doc = "0x04 - < CRC free data register"]
    #[inline(always)]
    pub const fn fdata(&self) -> &Fdata {
        &self.fdata
    }
    #[doc = "0x08 - < CRC control register"]
    #[inline(always)]
    pub const fn ctl(&self) -> &Ctl {
        &self.ctl
    }
}
#[doc = "data (rw) register accessor: < CRC data register\n\nYou can [`read`](crate::Reg::read) this register and get [`data::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@data`] module"]
#[doc(alias = "data")]
pub type Data = crate::Reg<data::DataSpec>;
#[doc = "< CRC data register"]
pub mod data;
#[doc = "fdata (rw) register accessor: < CRC free data register\n\nYou can [`read`](crate::Reg::read) this register and get [`fdata::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fdata::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fdata`] module"]
#[doc(alias = "fdata")]
pub type Fdata = crate::Reg<fdata::FdataSpec>;
#[doc = "< CRC free data register"]
pub mod fdata;
#[doc = "ctl (rw) register accessor: < CRC control register\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctl`] module"]
#[doc(alias = "ctl")]
pub type Ctl = crate::Reg<ctl::CtlSpec>;
#[doc = "< CRC control register"]
pub mod ctl;

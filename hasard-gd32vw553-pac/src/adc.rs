#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    stat: Stat,
    ctl0: Ctl0,
    ctl1: Ctl1,
    sampt0: Sampt0,
    sampt1: Sampt1,
    ioff0: Ioff0,
    ioff1: Ioff1,
    ioff2: Ioff2,
    ioff3: Ioff3,
    wdht: Wdht,
    wdlt: Wdlt,
    rsq0: Rsq0,
    rsq1: Rsq1,
    rsq2: Rsq2,
    isq: Isq,
    idata0: Idata0,
    idata1: Idata1,
    idata2: Idata2,
    idata3: Idata3,
    rdata: Rdata,
    _reserved20: [u8; 0x30],
    ovsampctl: Ovsampctl,
    _reserved21: [u8; 0x0280],
    cctl: Cctl,
}
impl RegisterBlock {
    #[doc = "0x00 - < ADC status register"]
    #[inline(always)]
    pub const fn stat(&self) -> &Stat {
        &self.stat
    }
    #[doc = "0x04 - < ADC control register 0"]
    #[inline(always)]
    pub const fn ctl0(&self) -> &Ctl0 {
        &self.ctl0
    }
    #[doc = "0x08 - < ADC control register 1"]
    #[inline(always)]
    pub const fn ctl1(&self) -> &Ctl1 {
        &self.ctl1
    }
    #[doc = "0x0c - < ADC sampling time register 0"]
    #[inline(always)]
    pub const fn sampt0(&self) -> &Sampt0 {
        &self.sampt0
    }
    #[doc = "0x10 - < ADC sampling time register 1"]
    #[inline(always)]
    pub const fn sampt1(&self) -> &Sampt1 {
        &self.sampt1
    }
    #[doc = "0x14 - < ADC inserted channel data offset register 0"]
    #[inline(always)]
    pub const fn ioff0(&self) -> &Ioff0 {
        &self.ioff0
    }
    #[doc = "0x18 - < ADC inserted channel data offset register 1"]
    #[inline(always)]
    pub const fn ioff1(&self) -> &Ioff1 {
        &self.ioff1
    }
    #[doc = "0x1c - < ADC inserted channel data offset register 2"]
    #[inline(always)]
    pub const fn ioff2(&self) -> &Ioff2 {
        &self.ioff2
    }
    #[doc = "0x20 - < ADC inserted channel data offset register 3"]
    #[inline(always)]
    pub const fn ioff3(&self) -> &Ioff3 {
        &self.ioff3
    }
    #[doc = "0x24 - < ADC watchdog high threshold register"]
    #[inline(always)]
    pub const fn wdht(&self) -> &Wdht {
        &self.wdht
    }
    #[doc = "0x28 - < ADC watchdog low threshold register"]
    #[inline(always)]
    pub const fn wdlt(&self) -> &Wdlt {
        &self.wdlt
    }
    #[doc = "0x2c - < ADC routine sequence register 0"]
    #[inline(always)]
    pub const fn rsq0(&self) -> &Rsq0 {
        &self.rsq0
    }
    #[doc = "0x30 - < ADC routine sequence register 1"]
    #[inline(always)]
    pub const fn rsq1(&self) -> &Rsq1 {
        &self.rsq1
    }
    #[doc = "0x34 - < ADC routine sequence register 2"]
    #[inline(always)]
    pub const fn rsq2(&self) -> &Rsq2 {
        &self.rsq2
    }
    #[doc = "0x38 - < ADC inserted sequence register"]
    #[inline(always)]
    pub const fn isq(&self) -> &Isq {
        &self.isq
    }
    #[doc = "0x3c - < ADC inserted data register 0"]
    #[inline(always)]
    pub const fn idata0(&self) -> &Idata0 {
        &self.idata0
    }
    #[doc = "0x40 - < ADC inserted data register 1"]
    #[inline(always)]
    pub const fn idata1(&self) -> &Idata1 {
        &self.idata1
    }
    #[doc = "0x44 - < ADC inserted data register 2"]
    #[inline(always)]
    pub const fn idata2(&self) -> &Idata2 {
        &self.idata2
    }
    #[doc = "0x48 - < ADC inserted data register 3"]
    #[inline(always)]
    pub const fn idata3(&self) -> &Idata3 {
        &self.idata3
    }
    #[doc = "0x4c - < ADC routine data register"]
    #[inline(always)]
    pub const fn rdata(&self) -> &Rdata {
        &self.rdata
    }
    #[doc = "0x80 - < ADC oversampling control register"]
    #[inline(always)]
    pub const fn ovsampctl(&self) -> &Ovsampctl {
        &self.ovsampctl
    }
    #[doc = "0x304 - < ADC commom control register"]
    #[inline(always)]
    pub const fn cctl(&self) -> &Cctl {
        &self.cctl
    }
}
#[doc = "stat (rw) register accessor: < ADC status register\n\nYou can [`read`](crate::Reg::read) this register and get [`stat::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`stat::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@stat`] module"]
#[doc(alias = "stat")]
pub type Stat = crate::Reg<stat::StatSpec>;
#[doc = "< ADC status register"]
pub mod stat;
#[doc = "ctl0 (rw) register accessor: < ADC control register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctl0`] module"]
#[doc(alias = "ctl0")]
pub type Ctl0 = crate::Reg<ctl0::Ctl0Spec>;
#[doc = "< ADC control register 0"]
pub mod ctl0;
#[doc = "ctl1 (rw) register accessor: < ADC control register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctl1`] module"]
#[doc(alias = "ctl1")]
pub type Ctl1 = crate::Reg<ctl1::Ctl1Spec>;
#[doc = "< ADC control register 1"]
pub mod ctl1;
#[doc = "sampt0 (rw) register accessor: < ADC sampling time register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`sampt0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sampt0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sampt0`] module"]
#[doc(alias = "sampt0")]
pub type Sampt0 = crate::Reg<sampt0::Sampt0Spec>;
#[doc = "< ADC sampling time register 0"]
pub mod sampt0;
#[doc = "sampt1 (rw) register accessor: < ADC sampling time register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`sampt1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sampt1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sampt1`] module"]
#[doc(alias = "sampt1")]
pub type Sampt1 = crate::Reg<sampt1::Sampt1Spec>;
#[doc = "< ADC sampling time register 1"]
pub mod sampt1;
#[doc = "ioff0 (rw) register accessor: < ADC inserted channel data offset register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`ioff0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ioff0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ioff0`] module"]
#[doc(alias = "ioff0")]
pub type Ioff0 = crate::Reg<ioff0::Ioff0Spec>;
#[doc = "< ADC inserted channel data offset register 0"]
pub mod ioff0;
#[doc = "ioff1 (rw) register accessor: < ADC inserted channel data offset register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`ioff1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ioff1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ioff1`] module"]
#[doc(alias = "ioff1")]
pub type Ioff1 = crate::Reg<ioff1::Ioff1Spec>;
#[doc = "< ADC inserted channel data offset register 1"]
pub mod ioff1;
#[doc = "ioff2 (rw) register accessor: < ADC inserted channel data offset register 2\n\nYou can [`read`](crate::Reg::read) this register and get [`ioff2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ioff2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ioff2`] module"]
#[doc(alias = "ioff2")]
pub type Ioff2 = crate::Reg<ioff2::Ioff2Spec>;
#[doc = "< ADC inserted channel data offset register 2"]
pub mod ioff2;
#[doc = "ioff3 (rw) register accessor: < ADC inserted channel data offset register 3\n\nYou can [`read`](crate::Reg::read) this register and get [`ioff3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ioff3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ioff3`] module"]
#[doc(alias = "ioff3")]
pub type Ioff3 = crate::Reg<ioff3::Ioff3Spec>;
#[doc = "< ADC inserted channel data offset register 3"]
pub mod ioff3;
#[doc = "wdht (rw) register accessor: < ADC watchdog high threshold register\n\nYou can [`read`](crate::Reg::read) this register and get [`wdht::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdht::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wdht`] module"]
#[doc(alias = "wdht")]
pub type Wdht = crate::Reg<wdht::WdhtSpec>;
#[doc = "< ADC watchdog high threshold register"]
pub mod wdht;
#[doc = "wdlt (rw) register accessor: < ADC watchdog low threshold register\n\nYou can [`read`](crate::Reg::read) this register and get [`wdlt::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdlt::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wdlt`] module"]
#[doc(alias = "wdlt")]
pub type Wdlt = crate::Reg<wdlt::WdltSpec>;
#[doc = "< ADC watchdog low threshold register"]
pub mod wdlt;
#[doc = "rsq0 (rw) register accessor: < ADC routine sequence register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`rsq0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rsq0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rsq0`] module"]
#[doc(alias = "rsq0")]
pub type Rsq0 = crate::Reg<rsq0::Rsq0Spec>;
#[doc = "< ADC routine sequence register 0"]
pub mod rsq0;
#[doc = "rsq1 (rw) register accessor: < ADC routine sequence register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`rsq1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rsq1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rsq1`] module"]
#[doc(alias = "rsq1")]
pub type Rsq1 = crate::Reg<rsq1::Rsq1Spec>;
#[doc = "< ADC routine sequence register 1"]
pub mod rsq1;
#[doc = "rsq2 (rw) register accessor: < ADC routine sequence register 2\n\nYou can [`read`](crate::Reg::read) this register and get [`rsq2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rsq2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rsq2`] module"]
#[doc(alias = "rsq2")]
pub type Rsq2 = crate::Reg<rsq2::Rsq2Spec>;
#[doc = "< ADC routine sequence register 2"]
pub mod rsq2;
#[doc = "isq (rw) register accessor: < ADC inserted sequence register\n\nYou can [`read`](crate::Reg::read) this register and get [`isq::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`isq::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@isq`] module"]
#[doc(alias = "isq")]
pub type Isq = crate::Reg<isq::IsqSpec>;
#[doc = "< ADC inserted sequence register"]
pub mod isq;
#[doc = "idata0 (rw) register accessor: < ADC inserted data register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`idata0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`idata0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@idata0`] module"]
#[doc(alias = "idata0")]
pub type Idata0 = crate::Reg<idata0::Idata0Spec>;
#[doc = "< ADC inserted data register 0"]
pub mod idata0;
#[doc = "idata1 (rw) register accessor: < ADC inserted data register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`idata1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`idata1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@idata1`] module"]
#[doc(alias = "idata1")]
pub type Idata1 = crate::Reg<idata1::Idata1Spec>;
#[doc = "< ADC inserted data register 1"]
pub mod idata1;
#[doc = "idata2 (rw) register accessor: < ADC inserted data register 2\n\nYou can [`read`](crate::Reg::read) this register and get [`idata2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`idata2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@idata2`] module"]
#[doc(alias = "idata2")]
pub type Idata2 = crate::Reg<idata2::Idata2Spec>;
#[doc = "< ADC inserted data register 2"]
pub mod idata2;
#[doc = "idata3 (rw) register accessor: < ADC inserted data register 3\n\nYou can [`read`](crate::Reg::read) this register and get [`idata3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`idata3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@idata3`] module"]
#[doc(alias = "idata3")]
pub type Idata3 = crate::Reg<idata3::Idata3Spec>;
#[doc = "< ADC inserted data register 3"]
pub mod idata3;
#[doc = "rdata (rw) register accessor: < ADC routine data register\n\nYou can [`read`](crate::Reg::read) this register and get [`rdata::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rdata::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rdata`] module"]
#[doc(alias = "rdata")]
pub type Rdata = crate::Reg<rdata::RdataSpec>;
#[doc = "< ADC routine data register"]
pub mod rdata;
#[doc = "ovsampctl (rw) register accessor: < ADC oversampling control register\n\nYou can [`read`](crate::Reg::read) this register and get [`ovsampctl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ovsampctl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ovsampctl`] module"]
#[doc(alias = "ovsampctl")]
pub type Ovsampctl = crate::Reg<ovsampctl::OvsampctlSpec>;
#[doc = "< ADC oversampling control register"]
pub mod ovsampctl;
#[doc = "cctl (rw) register accessor: < ADC commom control register\n\nYou can [`read`](crate::Reg::read) this register and get [`cctl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cctl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cctl`] module"]
#[doc(alias = "cctl")]
pub type Cctl = crate::Reg<cctl::CctlSpec>;
#[doc = "< ADC commom control register"]
pub mod cctl;

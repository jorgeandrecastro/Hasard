#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ctl0: Ctl0,
    ctl1: Ctl1,
    smcfg: Smcfg,
    dmainten: Dmainten,
    intf: Intf,
    swevg: Swevg,
    chctl0: Chctl0,
    chctl1: Chctl1,
    chctl2: Chctl2,
    cnt: Cnt,
    psc: Psc,
    car: Car,
    crep: Crep,
    ch0cv: Ch0cv,
    ch1cv: Ch1cv,
    ch2cv: Ch2cv,
    ch3cv: Ch3cv,
    cchp: Cchp,
    dmacfg: Dmacfg,
    dmatb: Dmatb,
    irmp: Irmp,
    _reserved21: [u8; 0xa8],
    cfg: Cfg,
}
impl RegisterBlock {
    #[doc = "0x00 - < TIMER control register 0"]
    #[inline(always)]
    pub const fn ctl0(&self) -> &Ctl0 {
        &self.ctl0
    }
    #[doc = "0x04 - < TIMER control register 1"]
    #[inline(always)]
    pub const fn ctl1(&self) -> &Ctl1 {
        &self.ctl1
    }
    #[doc = "0x08 - < TIMER slave mode configuration register"]
    #[inline(always)]
    pub const fn smcfg(&self) -> &Smcfg {
        &self.smcfg
    }
    #[doc = "0x0c - < TIMER DMA and interrupt enable register"]
    #[inline(always)]
    pub const fn dmainten(&self) -> &Dmainten {
        &self.dmainten
    }
    #[doc = "0x10 - < TIMER interrupt flag register"]
    #[inline(always)]
    pub const fn intf(&self) -> &Intf {
        &self.intf
    }
    #[doc = "0x14 - < TIMER software event generation register"]
    #[inline(always)]
    pub const fn swevg(&self) -> &Swevg {
        &self.swevg
    }
    #[doc = "0x18 - < TIMER channel control register 0"]
    #[inline(always)]
    pub const fn chctl0(&self) -> &Chctl0 {
        &self.chctl0
    }
    #[doc = "0x1c - < TIMER channel control register 1"]
    #[inline(always)]
    pub const fn chctl1(&self) -> &Chctl1 {
        &self.chctl1
    }
    #[doc = "0x20 - < TIMER channel control register 2"]
    #[inline(always)]
    pub const fn chctl2(&self) -> &Chctl2 {
        &self.chctl2
    }
    #[doc = "0x24 - < TIMER counter register"]
    #[inline(always)]
    pub const fn cnt(&self) -> &Cnt {
        &self.cnt
    }
    #[doc = "0x28 - < TIMER prescaler register"]
    #[inline(always)]
    pub const fn psc(&self) -> &Psc {
        &self.psc
    }
    #[doc = "0x2c - < TIMER counter auto reload register"]
    #[inline(always)]
    pub const fn car(&self) -> &Car {
        &self.car
    }
    #[doc = "0x30 - < TIMER counter repetition register"]
    #[inline(always)]
    pub const fn crep(&self) -> &Crep {
        &self.crep
    }
    #[doc = "0x34 - < TIMER channel 0 capture/compare value register"]
    #[inline(always)]
    pub const fn ch0cv(&self) -> &Ch0cv {
        &self.ch0cv
    }
    #[doc = "0x38 - < TIMER channel 1 capture/compare value register"]
    #[inline(always)]
    pub const fn ch1cv(&self) -> &Ch1cv {
        &self.ch1cv
    }
    #[doc = "0x3c - < TIMER channel 2 capture/compare value register"]
    #[inline(always)]
    pub const fn ch2cv(&self) -> &Ch2cv {
        &self.ch2cv
    }
    #[doc = "0x40 - < TIMER channel 3 capture/compare value register"]
    #[inline(always)]
    pub const fn ch3cv(&self) -> &Ch3cv {
        &self.ch3cv
    }
    #[doc = "0x44 - < TIMER complementary channel protection register"]
    #[inline(always)]
    pub const fn cchp(&self) -> &Cchp {
        &self.cchp
    }
    #[doc = "0x48 - < TIMER DMA configuration register"]
    #[inline(always)]
    pub const fn dmacfg(&self) -> &Dmacfg {
        &self.dmacfg
    }
    #[doc = "0x4c - < TIMER DMA transfer buffer register"]
    #[inline(always)]
    pub const fn dmatb(&self) -> &Dmatb {
        &self.dmatb
    }
    #[doc = "0x50 - < TIMER channel input remap register"]
    #[inline(always)]
    pub const fn irmp(&self) -> &Irmp {
        &self.irmp
    }
    #[doc = "0xfc - < TIMER configuration register"]
    #[inline(always)]
    pub const fn cfg(&self) -> &Cfg {
        &self.cfg
    }
}
#[doc = "ctl0 (rw) register accessor: < TIMER control register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctl0`] module"]
#[doc(alias = "ctl0")]
pub type Ctl0 = crate::Reg<ctl0::Ctl0Spec>;
#[doc = "< TIMER control register 0"]
pub mod ctl0;
#[doc = "ctl1 (rw) register accessor: < TIMER control register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctl1`] module"]
#[doc(alias = "ctl1")]
pub type Ctl1 = crate::Reg<ctl1::Ctl1Spec>;
#[doc = "< TIMER control register 1"]
pub mod ctl1;
#[doc = "smcfg (rw) register accessor: < TIMER slave mode configuration register\n\nYou can [`read`](crate::Reg::read) this register and get [`smcfg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`smcfg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@smcfg`] module"]
#[doc(alias = "smcfg")]
pub type Smcfg = crate::Reg<smcfg::SmcfgSpec>;
#[doc = "< TIMER slave mode configuration register"]
pub mod smcfg;
#[doc = "dmainten (rw) register accessor: < TIMER DMA and interrupt enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`dmainten::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmainten::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dmainten`] module"]
#[doc(alias = "dmainten")]
pub type Dmainten = crate::Reg<dmainten::DmaintenSpec>;
#[doc = "< TIMER DMA and interrupt enable register"]
pub mod dmainten;
#[doc = "intf (rw) register accessor: < TIMER interrupt flag register\n\nYou can [`read`](crate::Reg::read) this register and get [`intf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`intf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@intf`] module"]
#[doc(alias = "intf")]
pub type Intf = crate::Reg<intf::IntfSpec>;
#[doc = "< TIMER interrupt flag register"]
pub mod intf;
#[doc = "swevg (rw) register accessor: < TIMER software event generation register\n\nYou can [`read`](crate::Reg::read) this register and get [`swevg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`swevg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@swevg`] module"]
#[doc(alias = "swevg")]
pub type Swevg = crate::Reg<swevg::SwevgSpec>;
#[doc = "< TIMER software event generation register"]
pub mod swevg;
#[doc = "chctl0 (rw) register accessor: < TIMER channel control register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`chctl0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`chctl0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@chctl0`] module"]
#[doc(alias = "chctl0")]
pub type Chctl0 = crate::Reg<chctl0::Chctl0Spec>;
#[doc = "< TIMER channel control register 0"]
pub mod chctl0;
#[doc = "chctl1 (rw) register accessor: < TIMER channel control register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`chctl1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`chctl1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@chctl1`] module"]
#[doc(alias = "chctl1")]
pub type Chctl1 = crate::Reg<chctl1::Chctl1Spec>;
#[doc = "< TIMER channel control register 1"]
pub mod chctl1;
#[doc = "chctl2 (rw) register accessor: < TIMER channel control register 2\n\nYou can [`read`](crate::Reg::read) this register and get [`chctl2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`chctl2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@chctl2`] module"]
#[doc(alias = "chctl2")]
pub type Chctl2 = crate::Reg<chctl2::Chctl2Spec>;
#[doc = "< TIMER channel control register 2"]
pub mod chctl2;
#[doc = "cnt (rw) register accessor: < TIMER counter register\n\nYou can [`read`](crate::Reg::read) this register and get [`cnt::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cnt::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cnt`] module"]
#[doc(alias = "cnt")]
pub type Cnt = crate::Reg<cnt::CntSpec>;
#[doc = "< TIMER counter register"]
pub mod cnt;
#[doc = "psc (rw) register accessor: < TIMER prescaler register\n\nYou can [`read`](crate::Reg::read) this register and get [`psc::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`psc::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@psc`] module"]
#[doc(alias = "psc")]
pub type Psc = crate::Reg<psc::PscSpec>;
#[doc = "< TIMER prescaler register"]
pub mod psc;
#[doc = "car (rw) register accessor: < TIMER counter auto reload register\n\nYou can [`read`](crate::Reg::read) this register and get [`car::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`car::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@car`] module"]
#[doc(alias = "car")]
pub type Car = crate::Reg<car::CarSpec>;
#[doc = "< TIMER counter auto reload register"]
pub mod car;
#[doc = "crep (rw) register accessor: < TIMER counter repetition register\n\nYou can [`read`](crate::Reg::read) this register and get [`crep::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`crep::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@crep`] module"]
#[doc(alias = "crep")]
pub type Crep = crate::Reg<crep::CrepSpec>;
#[doc = "< TIMER counter repetition register"]
pub mod crep;
#[doc = "ch0cv (rw) register accessor: < TIMER channel 0 capture/compare value register\n\nYou can [`read`](crate::Reg::read) this register and get [`ch0cv::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch0cv::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch0cv`] module"]
#[doc(alias = "ch0cv")]
pub type Ch0cv = crate::Reg<ch0cv::Ch0cvSpec>;
#[doc = "< TIMER channel 0 capture/compare value register"]
pub mod ch0cv;
#[doc = "ch1cv (rw) register accessor: < TIMER channel 1 capture/compare value register\n\nYou can [`read`](crate::Reg::read) this register and get [`ch1cv::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch1cv::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch1cv`] module"]
#[doc(alias = "ch1cv")]
pub type Ch1cv = crate::Reg<ch1cv::Ch1cvSpec>;
#[doc = "< TIMER channel 1 capture/compare value register"]
pub mod ch1cv;
#[doc = "ch2cv (rw) register accessor: < TIMER channel 2 capture/compare value register\n\nYou can [`read`](crate::Reg::read) this register and get [`ch2cv::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch2cv::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch2cv`] module"]
#[doc(alias = "ch2cv")]
pub type Ch2cv = crate::Reg<ch2cv::Ch2cvSpec>;
#[doc = "< TIMER channel 2 capture/compare value register"]
pub mod ch2cv;
#[doc = "ch3cv (rw) register accessor: < TIMER channel 3 capture/compare value register\n\nYou can [`read`](crate::Reg::read) this register and get [`ch3cv::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch3cv::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch3cv`] module"]
#[doc(alias = "ch3cv")]
pub type Ch3cv = crate::Reg<ch3cv::Ch3cvSpec>;
#[doc = "< TIMER channel 3 capture/compare value register"]
pub mod ch3cv;
#[doc = "cchp (rw) register accessor: < TIMER complementary channel protection register\n\nYou can [`read`](crate::Reg::read) this register and get [`cchp::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cchp::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cchp`] module"]
#[doc(alias = "cchp")]
pub type Cchp = crate::Reg<cchp::CchpSpec>;
#[doc = "< TIMER complementary channel protection register"]
pub mod cchp;
#[doc = "dmacfg (rw) register accessor: < TIMER DMA configuration register\n\nYou can [`read`](crate::Reg::read) this register and get [`dmacfg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmacfg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dmacfg`] module"]
#[doc(alias = "dmacfg")]
pub type Dmacfg = crate::Reg<dmacfg::DmacfgSpec>;
#[doc = "< TIMER DMA configuration register"]
pub mod dmacfg;
#[doc = "dmatb (rw) register accessor: < TIMER DMA transfer buffer register\n\nYou can [`read`](crate::Reg::read) this register and get [`dmatb::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmatb::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dmatb`] module"]
#[doc(alias = "dmatb")]
pub type Dmatb = crate::Reg<dmatb::DmatbSpec>;
#[doc = "< TIMER DMA transfer buffer register"]
pub mod dmatb;
#[doc = "irmp (rw) register accessor: < TIMER channel input remap register\n\nYou can [`read`](crate::Reg::read) this register and get [`irmp::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`irmp::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@irmp`] module"]
#[doc(alias = "irmp")]
pub type Irmp = crate::Reg<irmp::IrmpSpec>;
#[doc = "< TIMER channel input remap register"]
pub mod irmp;
#[doc = "cfg (rw) register accessor: < TIMER configuration register\n\nYou can [`read`](crate::Reg::read) this register and get [`cfg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cfg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cfg`] module"]
#[doc(alias = "cfg")]
pub type Cfg = crate::Reg<cfg::CfgSpec>;
#[doc = "< TIMER configuration register"]
pub mod cfg;

#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ctl0: Ctl0,
    ctl1: Ctl1,
    saddr0: Saddr0,
    saddr1: Saddr1,
    timing: Timing,
    timeout: Timeout,
    stat: Stat,
    statc: Statc,
    pec: Pec,
    rdata: Rdata,
    tdata: Tdata,
    _reserved11: [u8; 0x64],
    ctl2: Ctl2,
}
impl RegisterBlock {
    #[doc = "0x00 - < I2C control register 0"]
    #[inline(always)]
    pub const fn ctl0(&self) -> &Ctl0 {
        &self.ctl0
    }
    #[doc = "0x04 - < I2C control register 1"]
    #[inline(always)]
    pub const fn ctl1(&self) -> &Ctl1 {
        &self.ctl1
    }
    #[doc = "0x08 - < I2C slave address register 0"]
    #[inline(always)]
    pub const fn saddr0(&self) -> &Saddr0 {
        &self.saddr0
    }
    #[doc = "0x0c - < I2C slave address register 1"]
    #[inline(always)]
    pub const fn saddr1(&self) -> &Saddr1 {
        &self.saddr1
    }
    #[doc = "0x10 - < I2C timing register"]
    #[inline(always)]
    pub const fn timing(&self) -> &Timing {
        &self.timing
    }
    #[doc = "0x14 - < I2C timeout register"]
    #[inline(always)]
    pub const fn timeout(&self) -> &Timeout {
        &self.timeout
    }
    #[doc = "0x18 - < I2C status register"]
    #[inline(always)]
    pub const fn stat(&self) -> &Stat {
        &self.stat
    }
    #[doc = "0x1c - < I2C status clear register"]
    #[inline(always)]
    pub const fn statc(&self) -> &Statc {
        &self.statc
    }
    #[doc = "0x20 - < I2C PEC register"]
    #[inline(always)]
    pub const fn pec(&self) -> &Pec {
        &self.pec
    }
    #[doc = "0x24 - < I2C receive data register"]
    #[inline(always)]
    pub const fn rdata(&self) -> &Rdata {
        &self.rdata
    }
    #[doc = "0x28 - < I2C transmit data register"]
    #[inline(always)]
    pub const fn tdata(&self) -> &Tdata {
        &self.tdata
    }
    #[doc = "0x90 - < I2C control register 2"]
    #[inline(always)]
    pub const fn ctl2(&self) -> &Ctl2 {
        &self.ctl2
    }
}
#[doc = "ctl0 (rw) register accessor: < I2C control register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctl0`] module"]
#[doc(alias = "ctl0")]
pub type Ctl0 = crate::Reg<ctl0::Ctl0Spec>;
#[doc = "< I2C control register 0"]
pub mod ctl0;
#[doc = "ctl1 (rw) register accessor: < I2C control register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctl1`] module"]
#[doc(alias = "ctl1")]
pub type Ctl1 = crate::Reg<ctl1::Ctl1Spec>;
#[doc = "< I2C control register 1"]
pub mod ctl1;
#[doc = "saddr0 (rw) register accessor: < I2C slave address register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`saddr0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`saddr0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@saddr0`] module"]
#[doc(alias = "saddr0")]
pub type Saddr0 = crate::Reg<saddr0::Saddr0Spec>;
#[doc = "< I2C slave address register 0"]
pub mod saddr0;
#[doc = "saddr1 (rw) register accessor: < I2C slave address register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`saddr1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`saddr1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@saddr1`] module"]
#[doc(alias = "saddr1")]
pub type Saddr1 = crate::Reg<saddr1::Saddr1Spec>;
#[doc = "< I2C slave address register 1"]
pub mod saddr1;
#[doc = "timing (rw) register accessor: < I2C timing register\n\nYou can [`read`](crate::Reg::read) this register and get [`timing::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timing::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timing`] module"]
#[doc(alias = "timing")]
pub type Timing = crate::Reg<timing::TimingSpec>;
#[doc = "< I2C timing register"]
pub mod timing;
#[doc = "timeout (rw) register accessor: < I2C timeout register\n\nYou can [`read`](crate::Reg::read) this register and get [`timeout::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timeout::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timeout`] module"]
#[doc(alias = "timeout")]
pub type Timeout = crate::Reg<timeout::TimeoutSpec>;
#[doc = "< I2C timeout register"]
pub mod timeout;
#[doc = "stat (rw) register accessor: < I2C status register\n\nYou can [`read`](crate::Reg::read) this register and get [`stat::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`stat::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@stat`] module"]
#[doc(alias = "stat")]
pub type Stat = crate::Reg<stat::StatSpec>;
#[doc = "< I2C status register"]
pub mod stat;
#[doc = "statc (rw) register accessor: < I2C status clear register\n\nYou can [`read`](crate::Reg::read) this register and get [`statc::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`statc::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@statc`] module"]
#[doc(alias = "statc")]
pub type Statc = crate::Reg<statc::StatcSpec>;
#[doc = "< I2C status clear register"]
pub mod statc;
#[doc = "pec (rw) register accessor: < I2C PEC register\n\nYou can [`read`](crate::Reg::read) this register and get [`pec::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pec::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pec`] module"]
#[doc(alias = "pec")]
pub type Pec = crate::Reg<pec::PecSpec>;
#[doc = "< I2C PEC register"]
pub mod pec;
#[doc = "rdata (rw) register accessor: < I2C receive data register\n\nYou can [`read`](crate::Reg::read) this register and get [`rdata::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rdata::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rdata`] module"]
#[doc(alias = "rdata")]
pub type Rdata = crate::Reg<rdata::RdataSpec>;
#[doc = "< I2C receive data register"]
pub mod rdata;
#[doc = "tdata (rw) register accessor: < I2C transmit data register\n\nYou can [`read`](crate::Reg::read) this register and get [`tdata::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tdata::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tdata`] module"]
#[doc(alias = "tdata")]
pub type Tdata = crate::Reg<tdata::TdataSpec>;
#[doc = "< I2C transmit data register"]
pub mod tdata;
#[doc = "ctl2 (rw) register accessor: < I2C control register 2\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctl2`] module"]
#[doc(alias = "ctl2")]
pub type Ctl2 = crate::Reg<ctl2::Ctl2Spec>;
#[doc = "< I2C control register 2"]
pub mod ctl2;

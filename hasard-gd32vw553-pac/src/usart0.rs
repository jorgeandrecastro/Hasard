#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ctl0: Ctl0,
    ctl1: Ctl1,
    ctl2: Ctl2,
    baud: Baud,
    gp: Gp,
    rt: Rt,
    cmd: Cmd,
    stat: Stat,
    intc: Intc,
    rdata: Rdata,
    tdata: Tdata,
    _reserved11: [u8; 0x94],
    chc: Chc,
    _reserved12: [u8; 0x0c],
    rfcs: Rfcs,
}
impl RegisterBlock {
    #[doc = "0x00 - < USART control register 0"]
    #[inline(always)]
    pub const fn ctl0(&self) -> &Ctl0 {
        &self.ctl0
    }
    #[doc = "0x04 - < USART control register 1"]
    #[inline(always)]
    pub const fn ctl1(&self) -> &Ctl1 {
        &self.ctl1
    }
    #[doc = "0x08 - < USART control register 2"]
    #[inline(always)]
    pub const fn ctl2(&self) -> &Ctl2 {
        &self.ctl2
    }
    #[doc = "0x0c - < USART baud rate register"]
    #[inline(always)]
    pub const fn baud(&self) -> &Baud {
        &self.baud
    }
    #[doc = "0x10 - < USART guard time and prescaler register"]
    #[inline(always)]
    pub const fn gp(&self) -> &Gp {
        &self.gp
    }
    #[doc = "0x14 - < USART receiver timeout register"]
    #[inline(always)]
    pub const fn rt(&self) -> &Rt {
        &self.rt
    }
    #[doc = "0x18 - < USART command register"]
    #[inline(always)]
    pub const fn cmd(&self) -> &Cmd {
        &self.cmd
    }
    #[doc = "0x1c - < USART status register"]
    #[inline(always)]
    pub const fn stat(&self) -> &Stat {
        &self.stat
    }
    #[doc = "0x20 - < USART status clear register"]
    #[inline(always)]
    pub const fn intc(&self) -> &Intc {
        &self.intc
    }
    #[doc = "0x24 - < USART receive data register"]
    #[inline(always)]
    pub const fn rdata(&self) -> &Rdata {
        &self.rdata
    }
    #[doc = "0x28 - < USART transmit data register"]
    #[inline(always)]
    pub const fn tdata(&self) -> &Tdata {
        &self.tdata
    }
    #[doc = "0xc0 - < USART coherence control register"]
    #[inline(always)]
    pub const fn chc(&self) -> &Chc {
        &self.chc
    }
    #[doc = "0xd0 - < USART receive FIFO control and status register"]
    #[inline(always)]
    pub const fn rfcs(&self) -> &Rfcs {
        &self.rfcs
    }
}
#[doc = "ctl0 (rw) register accessor: < USART control register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctl0`] module"]
#[doc(alias = "ctl0")]
pub type Ctl0 = crate::Reg<ctl0::Ctl0Spec>;
#[doc = "< USART control register 0"]
pub mod ctl0;
#[doc = "ctl1 (rw) register accessor: < USART control register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctl1`] module"]
#[doc(alias = "ctl1")]
pub type Ctl1 = crate::Reg<ctl1::Ctl1Spec>;
#[doc = "< USART control register 1"]
pub mod ctl1;
#[doc = "ctl2 (rw) register accessor: < USART control register 2\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctl2`] module"]
#[doc(alias = "ctl2")]
pub type Ctl2 = crate::Reg<ctl2::Ctl2Spec>;
#[doc = "< USART control register 2"]
pub mod ctl2;
#[doc = "baud (rw) register accessor: < USART baud rate register\n\nYou can [`read`](crate::Reg::read) this register and get [`baud::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`baud::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@baud`] module"]
#[doc(alias = "baud")]
pub type Baud = crate::Reg<baud::BaudSpec>;
#[doc = "< USART baud rate register"]
pub mod baud;
#[doc = "gp (rw) register accessor: < USART guard time and prescaler register\n\nYou can [`read`](crate::Reg::read) this register and get [`gp::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gp::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gp`] module"]
#[doc(alias = "gp")]
pub type Gp = crate::Reg<gp::GpSpec>;
#[doc = "< USART guard time and prescaler register"]
pub mod gp;
#[doc = "rt (rw) register accessor: < USART receiver timeout register\n\nYou can [`read`](crate::Reg::read) this register and get [`rt::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rt::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rt`] module"]
#[doc(alias = "rt")]
pub type Rt = crate::Reg<rt::RtSpec>;
#[doc = "< USART receiver timeout register"]
pub mod rt;
#[doc = "cmd (rw) register accessor: < USART command register\n\nYou can [`read`](crate::Reg::read) this register and get [`cmd::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmd::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmd`] module"]
#[doc(alias = "cmd")]
pub type Cmd = crate::Reg<cmd::CmdSpec>;
#[doc = "< USART command register"]
pub mod cmd;
#[doc = "stat (rw) register accessor: < USART status register\n\nYou can [`read`](crate::Reg::read) this register and get [`stat::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`stat::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@stat`] module"]
#[doc(alias = "stat")]
pub type Stat = crate::Reg<stat::StatSpec>;
#[doc = "< USART status register"]
pub mod stat;
#[doc = "intc (rw) register accessor: < USART status clear register\n\nYou can [`read`](crate::Reg::read) this register and get [`intc::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`intc::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@intc`] module"]
#[doc(alias = "intc")]
pub type Intc = crate::Reg<intc::IntcSpec>;
#[doc = "< USART status clear register"]
pub mod intc;
#[doc = "rdata (rw) register accessor: < USART receive data register\n\nYou can [`read`](crate::Reg::read) this register and get [`rdata::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rdata::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rdata`] module"]
#[doc(alias = "rdata")]
pub type Rdata = crate::Reg<rdata::RdataSpec>;
#[doc = "< USART receive data register"]
pub mod rdata;
#[doc = "tdata (rw) register accessor: < USART transmit data register\n\nYou can [`read`](crate::Reg::read) this register and get [`tdata::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tdata::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tdata`] module"]
#[doc(alias = "tdata")]
pub type Tdata = crate::Reg<tdata::TdataSpec>;
#[doc = "< USART transmit data register"]
pub mod tdata;
#[doc = "chc (rw) register accessor: < USART coherence control register\n\nYou can [`read`](crate::Reg::read) this register and get [`chc::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`chc::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@chc`] module"]
#[doc(alias = "chc")]
pub type Chc = crate::Reg<chc::ChcSpec>;
#[doc = "< USART coherence control register"]
pub mod chc;
#[doc = "rfcs (rw) register accessor: < USART receive FIFO control and status register\n\nYou can [`read`](crate::Reg::read) this register and get [`rfcs::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rfcs::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rfcs`] module"]
#[doc(alias = "rfcs")]
pub type Rfcs = crate::Reg<rfcs::RfcsSpec>;
#[doc = "< USART receive FIFO control and status register"]
pub mod rfcs;

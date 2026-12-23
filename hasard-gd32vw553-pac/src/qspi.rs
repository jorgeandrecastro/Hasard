#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ctl: Ctl,
    dcfg: Dcfg,
    stat: Stat,
    statc: Statc,
    dtlen: Dtlen,
    tcfg: Tcfg,
    addr: Addr,
    alte: Alte,
    data: Data,
    statmk: Statmk,
    statmatch: Statmatch,
    interval: Interval,
    tmout: Tmout,
    flush: Flush,
}
impl RegisterBlock {
    #[doc = "0x00 - < QSPI control register"]
    #[inline(always)]
    pub const fn ctl(&self) -> &Ctl {
        &self.ctl
    }
    #[doc = "0x04 - < QSPI device configuration register"]
    #[inline(always)]
    pub const fn dcfg(&self) -> &Dcfg {
        &self.dcfg
    }
    #[doc = "0x08 - < QSPI status register"]
    #[inline(always)]
    pub const fn stat(&self) -> &Stat {
        &self.stat
    }
    #[doc = "0x0c - < QSPI status clear register"]
    #[inline(always)]
    pub const fn statc(&self) -> &Statc {
        &self.statc
    }
    #[doc = "0x10 - < QSPI data length register"]
    #[inline(always)]
    pub const fn dtlen(&self) -> &Dtlen {
        &self.dtlen
    }
    #[doc = "0x14 - < QSPI transfer configuration register"]
    #[inline(always)]
    pub const fn tcfg(&self) -> &Tcfg {
        &self.tcfg
    }
    #[doc = "0x18 - < QSPI address register"]
    #[inline(always)]
    pub const fn addr(&self) -> &Addr {
        &self.addr
    }
    #[doc = "0x1c - < QSPI alternate bytes register"]
    #[inline(always)]
    pub const fn alte(&self) -> &Alte {
        &self.alte
    }
    #[doc = "0x20 - < QSPI data register"]
    #[inline(always)]
    pub const fn data(&self) -> &Data {
        &self.data
    }
    #[doc = "0x24 - < QSPI status mask register"]
    #[inline(always)]
    pub const fn statmk(&self) -> &Statmk {
        &self.statmk
    }
    #[doc = "0x28 - < QSPI status match register"]
    #[inline(always)]
    pub const fn statmatch(&self) -> &Statmatch {
        &self.statmatch
    }
    #[doc = "0x2c - < QSPI interval register"]
    #[inline(always)]
    pub const fn interval(&self) -> &Interval {
        &self.interval
    }
    #[doc = "0x30 - < QSPI timeout register"]
    #[inline(always)]
    pub const fn tmout(&self) -> &Tmout {
        &self.tmout
    }
    #[doc = "0x34 - < QSPI FIFO flush register"]
    #[inline(always)]
    pub const fn flush(&self) -> &Flush {
        &self.flush
    }
}
#[doc = "ctl (rw) register accessor: < QSPI control register\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctl`] module"]
#[doc(alias = "ctl")]
pub type Ctl = crate::Reg<ctl::CtlSpec>;
#[doc = "< QSPI control register"]
pub mod ctl;
#[doc = "dcfg (rw) register accessor: < QSPI device configuration register\n\nYou can [`read`](crate::Reg::read) this register and get [`dcfg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dcfg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dcfg`] module"]
#[doc(alias = "dcfg")]
pub type Dcfg = crate::Reg<dcfg::DcfgSpec>;
#[doc = "< QSPI device configuration register"]
pub mod dcfg;
#[doc = "stat (rw) register accessor: < QSPI status register\n\nYou can [`read`](crate::Reg::read) this register and get [`stat::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`stat::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@stat`] module"]
#[doc(alias = "stat")]
pub type Stat = crate::Reg<stat::StatSpec>;
#[doc = "< QSPI status register"]
pub mod stat;
#[doc = "statc (rw) register accessor: < QSPI status clear register\n\nYou can [`read`](crate::Reg::read) this register and get [`statc::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`statc::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@statc`] module"]
#[doc(alias = "statc")]
pub type Statc = crate::Reg<statc::StatcSpec>;
#[doc = "< QSPI status clear register"]
pub mod statc;
#[doc = "dtlen (rw) register accessor: < QSPI data length register\n\nYou can [`read`](crate::Reg::read) this register and get [`dtlen::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dtlen::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtlen`] module"]
#[doc(alias = "dtlen")]
pub type Dtlen = crate::Reg<dtlen::DtlenSpec>;
#[doc = "< QSPI data length register"]
pub mod dtlen;
#[doc = "tcfg (rw) register accessor: < QSPI transfer configuration register\n\nYou can [`read`](crate::Reg::read) this register and get [`tcfg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tcfg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tcfg`] module"]
#[doc(alias = "tcfg")]
pub type Tcfg = crate::Reg<tcfg::TcfgSpec>;
#[doc = "< QSPI transfer configuration register"]
pub mod tcfg;
#[doc = "addr (rw) register accessor: < QSPI address register\n\nYou can [`read`](crate::Reg::read) this register and get [`addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@addr`] module"]
#[doc(alias = "addr")]
pub type Addr = crate::Reg<addr::AddrSpec>;
#[doc = "< QSPI address register"]
pub mod addr;
#[doc = "alte (rw) register accessor: < QSPI alternate bytes register\n\nYou can [`read`](crate::Reg::read) this register and get [`alte::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`alte::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@alte`] module"]
#[doc(alias = "alte")]
pub type Alte = crate::Reg<alte::AlteSpec>;
#[doc = "< QSPI alternate bytes register"]
pub mod alte;
#[doc = "data (rw) register accessor: < QSPI data register\n\nYou can [`read`](crate::Reg::read) this register and get [`data::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@data`] module"]
#[doc(alias = "data")]
pub type Data = crate::Reg<data::DataSpec>;
#[doc = "< QSPI data register"]
pub mod data;
#[doc = "statmk (rw) register accessor: < QSPI status mask register\n\nYou can [`read`](crate::Reg::read) this register and get [`statmk::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`statmk::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@statmk`] module"]
#[doc(alias = "statmk")]
pub type Statmk = crate::Reg<statmk::StatmkSpec>;
#[doc = "< QSPI status mask register"]
pub mod statmk;
#[doc = "statmatch (rw) register accessor: < QSPI status match register\n\nYou can [`read`](crate::Reg::read) this register and get [`statmatch::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`statmatch::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@statmatch`] module"]
#[doc(alias = "statmatch")]
pub type Statmatch = crate::Reg<statmatch::StatmatchSpec>;
#[doc = "< QSPI status match register"]
pub mod statmatch;
#[doc = "interval (rw) register accessor: < QSPI interval register\n\nYou can [`read`](crate::Reg::read) this register and get [`interval::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`interval::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@interval`] module"]
#[doc(alias = "interval")]
pub type Interval = crate::Reg<interval::IntervalSpec>;
#[doc = "< QSPI interval register"]
pub mod interval;
#[doc = "tmout (rw) register accessor: < QSPI timeout register\n\nYou can [`read`](crate::Reg::read) this register and get [`tmout::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tmout::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tmout`] module"]
#[doc(alias = "tmout")]
pub type Tmout = crate::Reg<tmout::TmoutSpec>;
#[doc = "< QSPI timeout register"]
pub mod tmout;
#[doc = "flush (rw) register accessor: < QSPI FIFO flush register\n\nYou can [`read`](crate::Reg::read) this register and get [`flush::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flush::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@flush`] module"]
#[doc(alias = "flush")]
pub type Flush = crate::Reg<flush::FlushSpec>;
#[doc = "< QSPI FIFO flush register"]
pub mod flush;

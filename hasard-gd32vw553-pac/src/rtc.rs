#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    time: Time,
    date: Date,
    ctl: Ctl,
    stat: Stat,
    psc: Psc,
    wut: Wut,
    cosc: Cosc,
    alrm0td: Alrm0td,
    alrm1td: Alrm1td,
    wpk: Wpk,
    ss: Ss,
    shiftctl: Shiftctl,
    tts: Tts,
    dts: Dts,
    ssts: Ssts,
    hrfc: Hrfc,
    tamp: Tamp,
    alrm0ss: Alrm0ss,
    alrm1ss: Alrm1ss,
    _reserved19: [u8; 0x24],
    bkp0: Bkp0,
    bkp1: Bkp1,
    bkp2: Bkp2,
    bkp3: Bkp3,
    bkp4: Bkp4,
    bkp5: Bkp5,
    bkp6: Bkp6,
    bkp7: Bkp7,
    bkp8: Bkp8,
    bkp9: Bkp9,
    bkp10: Bkp10,
    bkp11: Bkp11,
    bkp12: Bkp12,
    bkp13: Bkp13,
    bkp14: Bkp14,
    bkp15: Bkp15,
    bkp16: Bkp16,
    bkp17: Bkp17,
    bkp18: Bkp18,
    bkp19: Bkp19,
}
impl RegisterBlock {
    #[doc = "0x00 - < RTC time of day register"]
    #[inline(always)]
    pub const fn time(&self) -> &Time {
        &self.time
    }
    #[doc = "0x04 - < RTC date register"]
    #[inline(always)]
    pub const fn date(&self) -> &Date {
        &self.date
    }
    #[doc = "0x08 - < RTC control register"]
    #[inline(always)]
    pub const fn ctl(&self) -> &Ctl {
        &self.ctl
    }
    #[doc = "0x0c - < RTC status register"]
    #[inline(always)]
    pub const fn stat(&self) -> &Stat {
        &self.stat
    }
    #[doc = "0x10 - < RTC time prescaler register"]
    #[inline(always)]
    pub const fn psc(&self) -> &Psc {
        &self.psc
    }
    #[doc = "0x14 - < RTC wakeup timer regiser"]
    #[inline(always)]
    pub const fn wut(&self) -> &Wut {
        &self.wut
    }
    #[doc = "0x18 - < RTC coarse calibration register"]
    #[inline(always)]
    pub const fn cosc(&self) -> &Cosc {
        &self.cosc
    }
    #[doc = "0x1c - < RTC alarm 0 time and date register"]
    #[inline(always)]
    pub const fn alrm0td(&self) -> &Alrm0td {
        &self.alrm0td
    }
    #[doc = "0x20 - < RTC alarm 1 time and date register"]
    #[inline(always)]
    pub const fn alrm1td(&self) -> &Alrm1td {
        &self.alrm1td
    }
    #[doc = "0x24 - < RTC write protection key register"]
    #[inline(always)]
    pub const fn wpk(&self) -> &Wpk {
        &self.wpk
    }
    #[doc = "0x28 - < RTC sub second register"]
    #[inline(always)]
    pub const fn ss(&self) -> &Ss {
        &self.ss
    }
    #[doc = "0x2c - < RTC shift function control register"]
    #[inline(always)]
    pub const fn shiftctl(&self) -> &Shiftctl {
        &self.shiftctl
    }
    #[doc = "0x30 - < RTC time of timestamp register"]
    #[inline(always)]
    pub const fn tts(&self) -> &Tts {
        &self.tts
    }
    #[doc = "0x34 - < RTC date of timestamp register"]
    #[inline(always)]
    pub const fn dts(&self) -> &Dts {
        &self.dts
    }
    #[doc = "0x38 - < RTC sub second of timestamp register"]
    #[inline(always)]
    pub const fn ssts(&self) -> &Ssts {
        &self.ssts
    }
    #[doc = "0x3c - < RTC high resolution frequency compensation registor"]
    #[inline(always)]
    pub const fn hrfc(&self) -> &Hrfc {
        &self.hrfc
    }
    #[doc = "0x40 - < RTC tamper register"]
    #[inline(always)]
    pub const fn tamp(&self) -> &Tamp {
        &self.tamp
    }
    #[doc = "0x44 - < RTC alarm 0 sub second register"]
    #[inline(always)]
    pub const fn alrm0ss(&self) -> &Alrm0ss {
        &self.alrm0ss
    }
    #[doc = "0x48 - < RTC alarm 1 sub second register"]
    #[inline(always)]
    pub const fn alrm1ss(&self) -> &Alrm1ss {
        &self.alrm1ss
    }
    #[doc = "0x70 - < RTC backup register"]
    #[inline(always)]
    pub const fn bkp0(&self) -> &Bkp0 {
        &self.bkp0
    }
    #[doc = "0x74 - < RTC backup register"]
    #[inline(always)]
    pub const fn bkp1(&self) -> &Bkp1 {
        &self.bkp1
    }
    #[doc = "0x78 - < RTC backup register"]
    #[inline(always)]
    pub const fn bkp2(&self) -> &Bkp2 {
        &self.bkp2
    }
    #[doc = "0x7c - < RTC backup register"]
    #[inline(always)]
    pub const fn bkp3(&self) -> &Bkp3 {
        &self.bkp3
    }
    #[doc = "0x80 - < RTC backup register"]
    #[inline(always)]
    pub const fn bkp4(&self) -> &Bkp4 {
        &self.bkp4
    }
    #[doc = "0x84 - < RTC backup register"]
    #[inline(always)]
    pub const fn bkp5(&self) -> &Bkp5 {
        &self.bkp5
    }
    #[doc = "0x88 - < RTC backup register"]
    #[inline(always)]
    pub const fn bkp6(&self) -> &Bkp6 {
        &self.bkp6
    }
    #[doc = "0x8c - < RTC backup register"]
    #[inline(always)]
    pub const fn bkp7(&self) -> &Bkp7 {
        &self.bkp7
    }
    #[doc = "0x90 - < RTC backup register"]
    #[inline(always)]
    pub const fn bkp8(&self) -> &Bkp8 {
        &self.bkp8
    }
    #[doc = "0x94 - < RTC backup register"]
    #[inline(always)]
    pub const fn bkp9(&self) -> &Bkp9 {
        &self.bkp9
    }
    #[doc = "0x98 - < RTC backup register"]
    #[inline(always)]
    pub const fn bkp10(&self) -> &Bkp10 {
        &self.bkp10
    }
    #[doc = "0x9c - < RTC backup register"]
    #[inline(always)]
    pub const fn bkp11(&self) -> &Bkp11 {
        &self.bkp11
    }
    #[doc = "0xa0 - < RTC backup register"]
    #[inline(always)]
    pub const fn bkp12(&self) -> &Bkp12 {
        &self.bkp12
    }
    #[doc = "0xa4 - < RTC backup register"]
    #[inline(always)]
    pub const fn bkp13(&self) -> &Bkp13 {
        &self.bkp13
    }
    #[doc = "0xa8 - < RTC backup register"]
    #[inline(always)]
    pub const fn bkp14(&self) -> &Bkp14 {
        &self.bkp14
    }
    #[doc = "0xac - < RTC backup register"]
    #[inline(always)]
    pub const fn bkp15(&self) -> &Bkp15 {
        &self.bkp15
    }
    #[doc = "0xb0 - < RTC backup register"]
    #[inline(always)]
    pub const fn bkp16(&self) -> &Bkp16 {
        &self.bkp16
    }
    #[doc = "0xb4 - < RTC backup register"]
    #[inline(always)]
    pub const fn bkp17(&self) -> &Bkp17 {
        &self.bkp17
    }
    #[doc = "0xb8 - < RTC backup register"]
    #[inline(always)]
    pub const fn bkp18(&self) -> &Bkp18 {
        &self.bkp18
    }
    #[doc = "0xbc - < RTC backup register"]
    #[inline(always)]
    pub const fn bkp19(&self) -> &Bkp19 {
        &self.bkp19
    }
}
#[doc = "time (rw) register accessor: < RTC time of day register\n\nYou can [`read`](crate::Reg::read) this register and get [`time::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`time::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@time`] module"]
#[doc(alias = "time")]
pub type Time = crate::Reg<time::TimeSpec>;
#[doc = "< RTC time of day register"]
pub mod time;
#[doc = "date (rw) register accessor: < RTC date register\n\nYou can [`read`](crate::Reg::read) this register and get [`date::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`date::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@date`] module"]
#[doc(alias = "date")]
pub type Date = crate::Reg<date::DateSpec>;
#[doc = "< RTC date register"]
pub mod date;
#[doc = "ctl (rw) register accessor: < RTC control register\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctl`] module"]
#[doc(alias = "ctl")]
pub type Ctl = crate::Reg<ctl::CtlSpec>;
#[doc = "< RTC control register"]
pub mod ctl;
#[doc = "stat (rw) register accessor: < RTC status register\n\nYou can [`read`](crate::Reg::read) this register and get [`stat::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`stat::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@stat`] module"]
#[doc(alias = "stat")]
pub type Stat = crate::Reg<stat::StatSpec>;
#[doc = "< RTC status register"]
pub mod stat;
#[doc = "psc (rw) register accessor: < RTC time prescaler register\n\nYou can [`read`](crate::Reg::read) this register and get [`psc::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`psc::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@psc`] module"]
#[doc(alias = "psc")]
pub type Psc = crate::Reg<psc::PscSpec>;
#[doc = "< RTC time prescaler register"]
pub mod psc;
#[doc = "wut (rw) register accessor: < RTC wakeup timer regiser\n\nYou can [`read`](crate::Reg::read) this register and get [`wut::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wut::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wut`] module"]
#[doc(alias = "wut")]
pub type Wut = crate::Reg<wut::WutSpec>;
#[doc = "< RTC wakeup timer regiser"]
pub mod wut;
#[doc = "cosc (rw) register accessor: < RTC coarse calibration register\n\nYou can [`read`](crate::Reg::read) this register and get [`cosc::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cosc::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cosc`] module"]
#[doc(alias = "cosc")]
pub type Cosc = crate::Reg<cosc::CoscSpec>;
#[doc = "< RTC coarse calibration register"]
pub mod cosc;
#[doc = "alrm0td (rw) register accessor: < RTC alarm 0 time and date register\n\nYou can [`read`](crate::Reg::read) this register and get [`alrm0td::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`alrm0td::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@alrm0td`] module"]
#[doc(alias = "alrm0td")]
pub type Alrm0td = crate::Reg<alrm0td::Alrm0tdSpec>;
#[doc = "< RTC alarm 0 time and date register"]
pub mod alrm0td;
#[doc = "alrm1td (rw) register accessor: < RTC alarm 1 time and date register\n\nYou can [`read`](crate::Reg::read) this register and get [`alrm1td::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`alrm1td::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@alrm1td`] module"]
#[doc(alias = "alrm1td")]
pub type Alrm1td = crate::Reg<alrm1td::Alrm1tdSpec>;
#[doc = "< RTC alarm 1 time and date register"]
pub mod alrm1td;
#[doc = "wpk (rw) register accessor: < RTC write protection key register\n\nYou can [`read`](crate::Reg::read) this register and get [`wpk::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wpk::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wpk`] module"]
#[doc(alias = "wpk")]
pub type Wpk = crate::Reg<wpk::WpkSpec>;
#[doc = "< RTC write protection key register"]
pub mod wpk;
#[doc = "ss (rw) register accessor: < RTC sub second register\n\nYou can [`read`](crate::Reg::read) this register and get [`ss::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ss::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ss`] module"]
#[doc(alias = "ss")]
pub type Ss = crate::Reg<ss::SsSpec>;
#[doc = "< RTC sub second register"]
pub mod ss;
#[doc = "shiftctl (rw) register accessor: < RTC shift function control register\n\nYou can [`read`](crate::Reg::read) this register and get [`shiftctl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`shiftctl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@shiftctl`] module"]
#[doc(alias = "shiftctl")]
pub type Shiftctl = crate::Reg<shiftctl::ShiftctlSpec>;
#[doc = "< RTC shift function control register"]
pub mod shiftctl;
#[doc = "tts (rw) register accessor: < RTC time of timestamp register\n\nYou can [`read`](crate::Reg::read) this register and get [`tts::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tts::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tts`] module"]
#[doc(alias = "tts")]
pub type Tts = crate::Reg<tts::TtsSpec>;
#[doc = "< RTC time of timestamp register"]
pub mod tts;
#[doc = "dts (rw) register accessor: < RTC date of timestamp register\n\nYou can [`read`](crate::Reg::read) this register and get [`dts::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dts::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dts`] module"]
#[doc(alias = "dts")]
pub type Dts = crate::Reg<dts::DtsSpec>;
#[doc = "< RTC date of timestamp register"]
pub mod dts;
#[doc = "ssts (rw) register accessor: < RTC sub second of timestamp register\n\nYou can [`read`](crate::Reg::read) this register and get [`ssts::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ssts::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ssts`] module"]
#[doc(alias = "ssts")]
pub type Ssts = crate::Reg<ssts::SstsSpec>;
#[doc = "< RTC sub second of timestamp register"]
pub mod ssts;
#[doc = "hrfc (rw) register accessor: < RTC high resolution frequency compensation registor\n\nYou can [`read`](crate::Reg::read) this register and get [`hrfc::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hrfc::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hrfc`] module"]
#[doc(alias = "hrfc")]
pub type Hrfc = crate::Reg<hrfc::HrfcSpec>;
#[doc = "< RTC high resolution frequency compensation registor"]
pub mod hrfc;
#[doc = "tamp (rw) register accessor: < RTC tamper register\n\nYou can [`read`](crate::Reg::read) this register and get [`tamp::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tamp::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tamp`] module"]
#[doc(alias = "tamp")]
pub type Tamp = crate::Reg<tamp::TampSpec>;
#[doc = "< RTC tamper register"]
pub mod tamp;
#[doc = "alrm0ss (rw) register accessor: < RTC alarm 0 sub second register\n\nYou can [`read`](crate::Reg::read) this register and get [`alrm0ss::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`alrm0ss::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@alrm0ss`] module"]
#[doc(alias = "alrm0ss")]
pub type Alrm0ss = crate::Reg<alrm0ss::Alrm0ssSpec>;
#[doc = "< RTC alarm 0 sub second register"]
pub mod alrm0ss;
#[doc = "alrm1ss (rw) register accessor: < RTC alarm 1 sub second register\n\nYou can [`read`](crate::Reg::read) this register and get [`alrm1ss::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`alrm1ss::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@alrm1ss`] module"]
#[doc(alias = "alrm1ss")]
pub type Alrm1ss = crate::Reg<alrm1ss::Alrm1ssSpec>;
#[doc = "< RTC alarm 1 sub second register"]
pub mod alrm1ss;
#[doc = "bkp0 (rw) register accessor: < RTC backup register\n\nYou can [`read`](crate::Reg::read) this register and get [`bkp0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bkp0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bkp0`] module"]
#[doc(alias = "bkp0")]
pub type Bkp0 = crate::Reg<bkp0::Bkp0Spec>;
#[doc = "< RTC backup register"]
pub mod bkp0;
#[doc = "bkp1 (rw) register accessor: < RTC backup register\n\nYou can [`read`](crate::Reg::read) this register and get [`bkp1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bkp1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bkp1`] module"]
#[doc(alias = "bkp1")]
pub type Bkp1 = crate::Reg<bkp1::Bkp1Spec>;
#[doc = "< RTC backup register"]
pub mod bkp1;
#[doc = "bkp2 (rw) register accessor: < RTC backup register\n\nYou can [`read`](crate::Reg::read) this register and get [`bkp2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bkp2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bkp2`] module"]
#[doc(alias = "bkp2")]
pub type Bkp2 = crate::Reg<bkp2::Bkp2Spec>;
#[doc = "< RTC backup register"]
pub mod bkp2;
#[doc = "bkp3 (rw) register accessor: < RTC backup register\n\nYou can [`read`](crate::Reg::read) this register and get [`bkp3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bkp3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bkp3`] module"]
#[doc(alias = "bkp3")]
pub type Bkp3 = crate::Reg<bkp3::Bkp3Spec>;
#[doc = "< RTC backup register"]
pub mod bkp3;
#[doc = "bkp4 (rw) register accessor: < RTC backup register\n\nYou can [`read`](crate::Reg::read) this register and get [`bkp4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bkp4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bkp4`] module"]
#[doc(alias = "bkp4")]
pub type Bkp4 = crate::Reg<bkp4::Bkp4Spec>;
#[doc = "< RTC backup register"]
pub mod bkp4;
#[doc = "bkp5 (rw) register accessor: < RTC backup register\n\nYou can [`read`](crate::Reg::read) this register and get [`bkp5::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bkp5::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bkp5`] module"]
#[doc(alias = "bkp5")]
pub type Bkp5 = crate::Reg<bkp5::Bkp5Spec>;
#[doc = "< RTC backup register"]
pub mod bkp5;
#[doc = "bkp6 (rw) register accessor: < RTC backup register\n\nYou can [`read`](crate::Reg::read) this register and get [`bkp6::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bkp6::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bkp6`] module"]
#[doc(alias = "bkp6")]
pub type Bkp6 = crate::Reg<bkp6::Bkp6Spec>;
#[doc = "< RTC backup register"]
pub mod bkp6;
#[doc = "bkp7 (rw) register accessor: < RTC backup register\n\nYou can [`read`](crate::Reg::read) this register and get [`bkp7::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bkp7::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bkp7`] module"]
#[doc(alias = "bkp7")]
pub type Bkp7 = crate::Reg<bkp7::Bkp7Spec>;
#[doc = "< RTC backup register"]
pub mod bkp7;
#[doc = "bkp8 (rw) register accessor: < RTC backup register\n\nYou can [`read`](crate::Reg::read) this register and get [`bkp8::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bkp8::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bkp8`] module"]
#[doc(alias = "bkp8")]
pub type Bkp8 = crate::Reg<bkp8::Bkp8Spec>;
#[doc = "< RTC backup register"]
pub mod bkp8;
#[doc = "bkp9 (rw) register accessor: < RTC backup register\n\nYou can [`read`](crate::Reg::read) this register and get [`bkp9::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bkp9::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bkp9`] module"]
#[doc(alias = "bkp9")]
pub type Bkp9 = crate::Reg<bkp9::Bkp9Spec>;
#[doc = "< RTC backup register"]
pub mod bkp9;
#[doc = "bkp10 (rw) register accessor: < RTC backup register\n\nYou can [`read`](crate::Reg::read) this register and get [`bkp10::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bkp10::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bkp10`] module"]
#[doc(alias = "bkp10")]
pub type Bkp10 = crate::Reg<bkp10::Bkp10Spec>;
#[doc = "< RTC backup register"]
pub mod bkp10;
#[doc = "bkp11 (rw) register accessor: < RTC backup register\n\nYou can [`read`](crate::Reg::read) this register and get [`bkp11::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bkp11::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bkp11`] module"]
#[doc(alias = "bkp11")]
pub type Bkp11 = crate::Reg<bkp11::Bkp11Spec>;
#[doc = "< RTC backup register"]
pub mod bkp11;
#[doc = "bkp12 (rw) register accessor: < RTC backup register\n\nYou can [`read`](crate::Reg::read) this register and get [`bkp12::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bkp12::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bkp12`] module"]
#[doc(alias = "bkp12")]
pub type Bkp12 = crate::Reg<bkp12::Bkp12Spec>;
#[doc = "< RTC backup register"]
pub mod bkp12;
#[doc = "bkp13 (rw) register accessor: < RTC backup register\n\nYou can [`read`](crate::Reg::read) this register and get [`bkp13::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bkp13::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bkp13`] module"]
#[doc(alias = "bkp13")]
pub type Bkp13 = crate::Reg<bkp13::Bkp13Spec>;
#[doc = "< RTC backup register"]
pub mod bkp13;
#[doc = "bkp14 (rw) register accessor: < RTC backup register\n\nYou can [`read`](crate::Reg::read) this register and get [`bkp14::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bkp14::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bkp14`] module"]
#[doc(alias = "bkp14")]
pub type Bkp14 = crate::Reg<bkp14::Bkp14Spec>;
#[doc = "< RTC backup register"]
pub mod bkp14;
#[doc = "bkp15 (rw) register accessor: < RTC backup register\n\nYou can [`read`](crate::Reg::read) this register and get [`bkp15::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bkp15::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bkp15`] module"]
#[doc(alias = "bkp15")]
pub type Bkp15 = crate::Reg<bkp15::Bkp15Spec>;
#[doc = "< RTC backup register"]
pub mod bkp15;
#[doc = "bkp16 (rw) register accessor: < RTC backup register\n\nYou can [`read`](crate::Reg::read) this register and get [`bkp16::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bkp16::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bkp16`] module"]
#[doc(alias = "bkp16")]
pub type Bkp16 = crate::Reg<bkp16::Bkp16Spec>;
#[doc = "< RTC backup register"]
pub mod bkp16;
#[doc = "bkp17 (rw) register accessor: < RTC backup register\n\nYou can [`read`](crate::Reg::read) this register and get [`bkp17::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bkp17::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bkp17`] module"]
#[doc(alias = "bkp17")]
pub type Bkp17 = crate::Reg<bkp17::Bkp17Spec>;
#[doc = "< RTC backup register"]
pub mod bkp17;
#[doc = "bkp18 (rw) register accessor: < RTC backup register\n\nYou can [`read`](crate::Reg::read) this register and get [`bkp18::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bkp18::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bkp18`] module"]
#[doc(alias = "bkp18")]
pub type Bkp18 = crate::Reg<bkp18::Bkp18Spec>;
#[doc = "< RTC backup register"]
pub mod bkp18;
#[doc = "bkp19 (rw) register accessor: < RTC backup register\n\nYou can [`read`](crate::Reg::read) this register and get [`bkp19::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bkp19::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bkp19`] module"]
#[doc(alias = "bkp19")]
pub type Bkp19 = crate::Reg<bkp19::Bkp19Spec>;
#[doc = "< RTC backup register"]
pub mod bkp19;

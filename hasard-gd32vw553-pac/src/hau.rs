#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ctl: Ctl,
    di: Di,
    cfg: Cfg,
    do0: Do0,
    do1: Do1,
    do2: Do2,
    do3: Do3,
    do4: Do4,
    inten: Inten,
    stat: Stat,
    _reserved10: [u8; 0xd0],
    ctxs0: Ctxs0,
    ctxs1: Ctxs1,
    ctxs2: Ctxs2,
    ctxs3: Ctxs3,
    ctxs4: Ctxs4,
    ctxs5: Ctxs5,
    ctxs6: Ctxs6,
    ctxs7: Ctxs7,
    ctxs8: Ctxs8,
    ctxs9: Ctxs9,
    ctxs10: Ctxs10,
    ctxs11: Ctxs11,
    ctxs12: Ctxs12,
    ctxs13: Ctxs13,
    ctxs14: Ctxs14,
    ctxs15: Ctxs15,
    ctxs16: Ctxs16,
    ctxs17: Ctxs17,
    ctxs18: Ctxs18,
    ctxs19: Ctxs19,
    ctxs20: Ctxs20,
    ctxs21: Ctxs21,
    ctxs22: Ctxs22,
    ctxs23: Ctxs23,
    ctxs24: Ctxs24,
    ctxs25: Ctxs25,
    ctxs26: Ctxs26,
    ctxs27: Ctxs27,
    ctxs28: Ctxs28,
    ctxs29: Ctxs29,
    ctxs30: Ctxs30,
    ctxs31: Ctxs31,
    ctxs32: Ctxs32,
    ctxs33: Ctxs33,
    ctxs34: Ctxs34,
    ctxs35: Ctxs35,
    ctxs36: Ctxs36,
    ctxs37: Ctxs37,
    ctxs38: Ctxs38,
    ctxs39: Ctxs39,
    ctxs40: Ctxs40,
    ctxs41: Ctxs41,
    ctxs42: Ctxs42,
    ctxs43: Ctxs43,
    ctxs44: Ctxs44,
    ctxs45: Ctxs45,
    ctxs46: Ctxs46,
    ctxs47: Ctxs47,
    ctxs48: Ctxs48,
    ctxs49: Ctxs49,
    ctxs50: Ctxs50,
    ctxs51: Ctxs51,
    ctxs52: Ctxs52,
    ctxs53: Ctxs53,
    _reserved64: [u8; 0x0154],
    do5: Do5,
    do6: Do6,
    do7: Do7,
}
impl RegisterBlock {
    #[doc = "0x00 - < control register"]
    #[inline(always)]
    pub const fn ctl(&self) -> &Ctl {
        &self.ctl
    }
    #[doc = "0x04 - < data input register"]
    #[inline(always)]
    pub const fn di(&self) -> &Di {
        &self.di
    }
    #[doc = "0x08 - < configuration register"]
    #[inline(always)]
    pub const fn cfg(&self) -> &Cfg {
        &self.cfg
    }
    #[doc = "0x0c - < data output register 0"]
    #[inline(always)]
    pub const fn do0(&self) -> &Do0 {
        &self.do0
    }
    #[doc = "0x10 - < data output register 1"]
    #[inline(always)]
    pub const fn do1(&self) -> &Do1 {
        &self.do1
    }
    #[doc = "0x14 - < data output register 2"]
    #[inline(always)]
    pub const fn do2(&self) -> &Do2 {
        &self.do2
    }
    #[doc = "0x18 - < data output register 3"]
    #[inline(always)]
    pub const fn do3(&self) -> &Do3 {
        &self.do3
    }
    #[doc = "0x1c - < data output register 4"]
    #[inline(always)]
    pub const fn do4(&self) -> &Do4 {
        &self.do4
    }
    #[doc = "0x20 - < interrupt enable register"]
    #[inline(always)]
    pub const fn inten(&self) -> &Inten {
        &self.inten
    }
    #[doc = "0x24 - < status and interrupt flag register"]
    #[inline(always)]
    pub const fn stat(&self) -> &Stat {
        &self.stat
    }
    #[doc = "0xf8 - < context switch register, 0<=53"]
    #[inline(always)]
    pub const fn ctxs0(&self) -> &Ctxs0 {
        &self.ctxs0
    }
    #[doc = "0xfc - < context switch register, 1<=53"]
    #[inline(always)]
    pub const fn ctxs1(&self) -> &Ctxs1 {
        &self.ctxs1
    }
    #[doc = "0x100 - < context switch register, 2<=53"]
    #[inline(always)]
    pub const fn ctxs2(&self) -> &Ctxs2 {
        &self.ctxs2
    }
    #[doc = "0x104 - < context switch register, 3<=53"]
    #[inline(always)]
    pub const fn ctxs3(&self) -> &Ctxs3 {
        &self.ctxs3
    }
    #[doc = "0x108 - < context switch register, 4<=53"]
    #[inline(always)]
    pub const fn ctxs4(&self) -> &Ctxs4 {
        &self.ctxs4
    }
    #[doc = "0x10c - < context switch register, 5<=53"]
    #[inline(always)]
    pub const fn ctxs5(&self) -> &Ctxs5 {
        &self.ctxs5
    }
    #[doc = "0x110 - < context switch register, 6<=53"]
    #[inline(always)]
    pub const fn ctxs6(&self) -> &Ctxs6 {
        &self.ctxs6
    }
    #[doc = "0x114 - < context switch register, 7<=53"]
    #[inline(always)]
    pub const fn ctxs7(&self) -> &Ctxs7 {
        &self.ctxs7
    }
    #[doc = "0x118 - < context switch register, 8<=53"]
    #[inline(always)]
    pub const fn ctxs8(&self) -> &Ctxs8 {
        &self.ctxs8
    }
    #[doc = "0x11c - < context switch register, 9<=53"]
    #[inline(always)]
    pub const fn ctxs9(&self) -> &Ctxs9 {
        &self.ctxs9
    }
    #[doc = "0x120 - < context switch register, 10<=53"]
    #[inline(always)]
    pub const fn ctxs10(&self) -> &Ctxs10 {
        &self.ctxs10
    }
    #[doc = "0x124 - < context switch register, 11<=53"]
    #[inline(always)]
    pub const fn ctxs11(&self) -> &Ctxs11 {
        &self.ctxs11
    }
    #[doc = "0x128 - < context switch register, 12<=53"]
    #[inline(always)]
    pub const fn ctxs12(&self) -> &Ctxs12 {
        &self.ctxs12
    }
    #[doc = "0x12c - < context switch register, 13<=53"]
    #[inline(always)]
    pub const fn ctxs13(&self) -> &Ctxs13 {
        &self.ctxs13
    }
    #[doc = "0x130 - < context switch register, 14<=53"]
    #[inline(always)]
    pub const fn ctxs14(&self) -> &Ctxs14 {
        &self.ctxs14
    }
    #[doc = "0x134 - < context switch register, 15<=53"]
    #[inline(always)]
    pub const fn ctxs15(&self) -> &Ctxs15 {
        &self.ctxs15
    }
    #[doc = "0x138 - < context switch register, 16<=53"]
    #[inline(always)]
    pub const fn ctxs16(&self) -> &Ctxs16 {
        &self.ctxs16
    }
    #[doc = "0x13c - < context switch register, 17<=53"]
    #[inline(always)]
    pub const fn ctxs17(&self) -> &Ctxs17 {
        &self.ctxs17
    }
    #[doc = "0x140 - < context switch register, 18<=53"]
    #[inline(always)]
    pub const fn ctxs18(&self) -> &Ctxs18 {
        &self.ctxs18
    }
    #[doc = "0x144 - < context switch register, 19<=53"]
    #[inline(always)]
    pub const fn ctxs19(&self) -> &Ctxs19 {
        &self.ctxs19
    }
    #[doc = "0x148 - < context switch register, 20<=53"]
    #[inline(always)]
    pub const fn ctxs20(&self) -> &Ctxs20 {
        &self.ctxs20
    }
    #[doc = "0x14c - < context switch register, 21<=53"]
    #[inline(always)]
    pub const fn ctxs21(&self) -> &Ctxs21 {
        &self.ctxs21
    }
    #[doc = "0x150 - < context switch register, 22<=53"]
    #[inline(always)]
    pub const fn ctxs22(&self) -> &Ctxs22 {
        &self.ctxs22
    }
    #[doc = "0x154 - < context switch register, 23<=53"]
    #[inline(always)]
    pub const fn ctxs23(&self) -> &Ctxs23 {
        &self.ctxs23
    }
    #[doc = "0x158 - < context switch register, 24<=53"]
    #[inline(always)]
    pub const fn ctxs24(&self) -> &Ctxs24 {
        &self.ctxs24
    }
    #[doc = "0x15c - < context switch register, 25<=53"]
    #[inline(always)]
    pub const fn ctxs25(&self) -> &Ctxs25 {
        &self.ctxs25
    }
    #[doc = "0x160 - < context switch register, 26<=53"]
    #[inline(always)]
    pub const fn ctxs26(&self) -> &Ctxs26 {
        &self.ctxs26
    }
    #[doc = "0x164 - < context switch register, 27<=53"]
    #[inline(always)]
    pub const fn ctxs27(&self) -> &Ctxs27 {
        &self.ctxs27
    }
    #[doc = "0x168 - < context switch register, 28<=53"]
    #[inline(always)]
    pub const fn ctxs28(&self) -> &Ctxs28 {
        &self.ctxs28
    }
    #[doc = "0x16c - < context switch register, 29<=53"]
    #[inline(always)]
    pub const fn ctxs29(&self) -> &Ctxs29 {
        &self.ctxs29
    }
    #[doc = "0x170 - < context switch register, 30<=53"]
    #[inline(always)]
    pub const fn ctxs30(&self) -> &Ctxs30 {
        &self.ctxs30
    }
    #[doc = "0x174 - < context switch register, 31<=53"]
    #[inline(always)]
    pub const fn ctxs31(&self) -> &Ctxs31 {
        &self.ctxs31
    }
    #[doc = "0x178 - < context switch register, 32<=53"]
    #[inline(always)]
    pub const fn ctxs32(&self) -> &Ctxs32 {
        &self.ctxs32
    }
    #[doc = "0x17c - < context switch register, 33<=53"]
    #[inline(always)]
    pub const fn ctxs33(&self) -> &Ctxs33 {
        &self.ctxs33
    }
    #[doc = "0x180 - < context switch register, 34<=53"]
    #[inline(always)]
    pub const fn ctxs34(&self) -> &Ctxs34 {
        &self.ctxs34
    }
    #[doc = "0x184 - < context switch register, 35<=53"]
    #[inline(always)]
    pub const fn ctxs35(&self) -> &Ctxs35 {
        &self.ctxs35
    }
    #[doc = "0x188 - < context switch register, 36<=53"]
    #[inline(always)]
    pub const fn ctxs36(&self) -> &Ctxs36 {
        &self.ctxs36
    }
    #[doc = "0x18c - < context switch register, 37<=53"]
    #[inline(always)]
    pub const fn ctxs37(&self) -> &Ctxs37 {
        &self.ctxs37
    }
    #[doc = "0x190 - < context switch register, 38<=53"]
    #[inline(always)]
    pub const fn ctxs38(&self) -> &Ctxs38 {
        &self.ctxs38
    }
    #[doc = "0x194 - < context switch register, 39<=53"]
    #[inline(always)]
    pub const fn ctxs39(&self) -> &Ctxs39 {
        &self.ctxs39
    }
    #[doc = "0x198 - < context switch register, 40<=53"]
    #[inline(always)]
    pub const fn ctxs40(&self) -> &Ctxs40 {
        &self.ctxs40
    }
    #[doc = "0x19c - < context switch register, 41<=53"]
    #[inline(always)]
    pub const fn ctxs41(&self) -> &Ctxs41 {
        &self.ctxs41
    }
    #[doc = "0x1a0 - < context switch register, 42<=53"]
    #[inline(always)]
    pub const fn ctxs42(&self) -> &Ctxs42 {
        &self.ctxs42
    }
    #[doc = "0x1a4 - < context switch register, 43<=53"]
    #[inline(always)]
    pub const fn ctxs43(&self) -> &Ctxs43 {
        &self.ctxs43
    }
    #[doc = "0x1a8 - < context switch register, 44<=53"]
    #[inline(always)]
    pub const fn ctxs44(&self) -> &Ctxs44 {
        &self.ctxs44
    }
    #[doc = "0x1ac - < context switch register, 45<=53"]
    #[inline(always)]
    pub const fn ctxs45(&self) -> &Ctxs45 {
        &self.ctxs45
    }
    #[doc = "0x1b0 - < context switch register, 46<=53"]
    #[inline(always)]
    pub const fn ctxs46(&self) -> &Ctxs46 {
        &self.ctxs46
    }
    #[doc = "0x1b4 - < context switch register, 47<=53"]
    #[inline(always)]
    pub const fn ctxs47(&self) -> &Ctxs47 {
        &self.ctxs47
    }
    #[doc = "0x1b8 - < context switch register, 48<=53"]
    #[inline(always)]
    pub const fn ctxs48(&self) -> &Ctxs48 {
        &self.ctxs48
    }
    #[doc = "0x1bc - < context switch register, 49<=53"]
    #[inline(always)]
    pub const fn ctxs49(&self) -> &Ctxs49 {
        &self.ctxs49
    }
    #[doc = "0x1c0 - < context switch register, 50<=53"]
    #[inline(always)]
    pub const fn ctxs50(&self) -> &Ctxs50 {
        &self.ctxs50
    }
    #[doc = "0x1c4 - < context switch register, 51<=53"]
    #[inline(always)]
    pub const fn ctxs51(&self) -> &Ctxs51 {
        &self.ctxs51
    }
    #[doc = "0x1c8 - < context switch register, 52<=53"]
    #[inline(always)]
    pub const fn ctxs52(&self) -> &Ctxs52 {
        &self.ctxs52
    }
    #[doc = "0x1cc - < context switch register, 53<=53"]
    #[inline(always)]
    pub const fn ctxs53(&self) -> &Ctxs53 {
        &self.ctxs53
    }
    #[doc = "0x324 - < data output register 5"]
    #[inline(always)]
    pub const fn do5(&self) -> &Do5 {
        &self.do5
    }
    #[doc = "0x328 - < data output register 6"]
    #[inline(always)]
    pub const fn do6(&self) -> &Do6 {
        &self.do6
    }
    #[doc = "0x32c - < data output register 7"]
    #[inline(always)]
    pub const fn do7(&self) -> &Do7 {
        &self.do7
    }
}
#[doc = "ctl (rw) register accessor: < control register\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctl`] module"]
#[doc(alias = "ctl")]
pub type Ctl = crate::Reg<ctl::CtlSpec>;
#[doc = "< control register"]
pub mod ctl;
#[doc = "di (rw) register accessor: < data input register\n\nYou can [`read`](crate::Reg::read) this register and get [`di::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`di::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@di`] module"]
#[doc(alias = "di")]
pub type Di = crate::Reg<di::DiSpec>;
#[doc = "< data input register"]
pub mod di;
#[doc = "cfg (rw) register accessor: < configuration register\n\nYou can [`read`](crate::Reg::read) this register and get [`cfg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cfg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cfg`] module"]
#[doc(alias = "cfg")]
pub type Cfg = crate::Reg<cfg::CfgSpec>;
#[doc = "< configuration register"]
pub mod cfg;
#[doc = "do0 (rw) register accessor: < data output register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`do0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`do0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@do0`] module"]
#[doc(alias = "do0")]
pub type Do0 = crate::Reg<do0::Do0Spec>;
#[doc = "< data output register 0"]
pub mod do0;
#[doc = "do1 (rw) register accessor: < data output register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`do1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`do1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@do1`] module"]
#[doc(alias = "do1")]
pub type Do1 = crate::Reg<do1::Do1Spec>;
#[doc = "< data output register 1"]
pub mod do1;
#[doc = "do2 (rw) register accessor: < data output register 2\n\nYou can [`read`](crate::Reg::read) this register and get [`do2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`do2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@do2`] module"]
#[doc(alias = "do2")]
pub type Do2 = crate::Reg<do2::Do2Spec>;
#[doc = "< data output register 2"]
pub mod do2;
#[doc = "do3 (rw) register accessor: < data output register 3\n\nYou can [`read`](crate::Reg::read) this register and get [`do3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`do3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@do3`] module"]
#[doc(alias = "do3")]
pub type Do3 = crate::Reg<do3::Do3Spec>;
#[doc = "< data output register 3"]
pub mod do3;
#[doc = "do4 (rw) register accessor: < data output register 4\n\nYou can [`read`](crate::Reg::read) this register and get [`do4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`do4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@do4`] module"]
#[doc(alias = "do4")]
pub type Do4 = crate::Reg<do4::Do4Spec>;
#[doc = "< data output register 4"]
pub mod do4;
#[doc = "inten (rw) register accessor: < interrupt enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`inten::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`inten::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@inten`] module"]
#[doc(alias = "inten")]
pub type Inten = crate::Reg<inten::IntenSpec>;
#[doc = "< interrupt enable register"]
pub mod inten;
#[doc = "stat (rw) register accessor: < status and interrupt flag register\n\nYou can [`read`](crate::Reg::read) this register and get [`stat::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`stat::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@stat`] module"]
#[doc(alias = "stat")]
pub type Stat = crate::Reg<stat::StatSpec>;
#[doc = "< status and interrupt flag register"]
pub mod stat;
#[doc = "ctxs0 (rw) register accessor: < context switch register, 0<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs0`] module"]
#[doc(alias = "ctxs0")]
pub type Ctxs0 = crate::Reg<ctxs0::Ctxs0Spec>;
#[doc = "< context switch register, 0<=53"]
pub mod ctxs0;
#[doc = "ctxs1 (rw) register accessor: < context switch register, 1<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs1`] module"]
#[doc(alias = "ctxs1")]
pub type Ctxs1 = crate::Reg<ctxs1::Ctxs1Spec>;
#[doc = "< context switch register, 1<=53"]
pub mod ctxs1;
#[doc = "ctxs2 (rw) register accessor: < context switch register, 2<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs2`] module"]
#[doc(alias = "ctxs2")]
pub type Ctxs2 = crate::Reg<ctxs2::Ctxs2Spec>;
#[doc = "< context switch register, 2<=53"]
pub mod ctxs2;
#[doc = "ctxs3 (rw) register accessor: < context switch register, 3<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs3`] module"]
#[doc(alias = "ctxs3")]
pub type Ctxs3 = crate::Reg<ctxs3::Ctxs3Spec>;
#[doc = "< context switch register, 3<=53"]
pub mod ctxs3;
#[doc = "ctxs4 (rw) register accessor: < context switch register, 4<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs4`] module"]
#[doc(alias = "ctxs4")]
pub type Ctxs4 = crate::Reg<ctxs4::Ctxs4Spec>;
#[doc = "< context switch register, 4<=53"]
pub mod ctxs4;
#[doc = "ctxs5 (rw) register accessor: < context switch register, 5<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs5::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs5::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs5`] module"]
#[doc(alias = "ctxs5")]
pub type Ctxs5 = crate::Reg<ctxs5::Ctxs5Spec>;
#[doc = "< context switch register, 5<=53"]
pub mod ctxs5;
#[doc = "ctxs6 (rw) register accessor: < context switch register, 6<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs6::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs6::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs6`] module"]
#[doc(alias = "ctxs6")]
pub type Ctxs6 = crate::Reg<ctxs6::Ctxs6Spec>;
#[doc = "< context switch register, 6<=53"]
pub mod ctxs6;
#[doc = "ctxs7 (rw) register accessor: < context switch register, 7<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs7::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs7::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs7`] module"]
#[doc(alias = "ctxs7")]
pub type Ctxs7 = crate::Reg<ctxs7::Ctxs7Spec>;
#[doc = "< context switch register, 7<=53"]
pub mod ctxs7;
#[doc = "ctxs8 (rw) register accessor: < context switch register, 8<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs8::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs8::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs8`] module"]
#[doc(alias = "ctxs8")]
pub type Ctxs8 = crate::Reg<ctxs8::Ctxs8Spec>;
#[doc = "< context switch register, 8<=53"]
pub mod ctxs8;
#[doc = "ctxs9 (rw) register accessor: < context switch register, 9<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs9::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs9::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs9`] module"]
#[doc(alias = "ctxs9")]
pub type Ctxs9 = crate::Reg<ctxs9::Ctxs9Spec>;
#[doc = "< context switch register, 9<=53"]
pub mod ctxs9;
#[doc = "ctxs10 (rw) register accessor: < context switch register, 10<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs10::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs10::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs10`] module"]
#[doc(alias = "ctxs10")]
pub type Ctxs10 = crate::Reg<ctxs10::Ctxs10Spec>;
#[doc = "< context switch register, 10<=53"]
pub mod ctxs10;
#[doc = "ctxs11 (rw) register accessor: < context switch register, 11<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs11::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs11::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs11`] module"]
#[doc(alias = "ctxs11")]
pub type Ctxs11 = crate::Reg<ctxs11::Ctxs11Spec>;
#[doc = "< context switch register, 11<=53"]
pub mod ctxs11;
#[doc = "ctxs12 (rw) register accessor: < context switch register, 12<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs12::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs12::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs12`] module"]
#[doc(alias = "ctxs12")]
pub type Ctxs12 = crate::Reg<ctxs12::Ctxs12Spec>;
#[doc = "< context switch register, 12<=53"]
pub mod ctxs12;
#[doc = "ctxs13 (rw) register accessor: < context switch register, 13<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs13::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs13::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs13`] module"]
#[doc(alias = "ctxs13")]
pub type Ctxs13 = crate::Reg<ctxs13::Ctxs13Spec>;
#[doc = "< context switch register, 13<=53"]
pub mod ctxs13;
#[doc = "ctxs14 (rw) register accessor: < context switch register, 14<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs14::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs14::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs14`] module"]
#[doc(alias = "ctxs14")]
pub type Ctxs14 = crate::Reg<ctxs14::Ctxs14Spec>;
#[doc = "< context switch register, 14<=53"]
pub mod ctxs14;
#[doc = "ctxs15 (rw) register accessor: < context switch register, 15<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs15::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs15::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs15`] module"]
#[doc(alias = "ctxs15")]
pub type Ctxs15 = crate::Reg<ctxs15::Ctxs15Spec>;
#[doc = "< context switch register, 15<=53"]
pub mod ctxs15;
#[doc = "ctxs16 (rw) register accessor: < context switch register, 16<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs16::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs16::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs16`] module"]
#[doc(alias = "ctxs16")]
pub type Ctxs16 = crate::Reg<ctxs16::Ctxs16Spec>;
#[doc = "< context switch register, 16<=53"]
pub mod ctxs16;
#[doc = "ctxs17 (rw) register accessor: < context switch register, 17<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs17::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs17::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs17`] module"]
#[doc(alias = "ctxs17")]
pub type Ctxs17 = crate::Reg<ctxs17::Ctxs17Spec>;
#[doc = "< context switch register, 17<=53"]
pub mod ctxs17;
#[doc = "ctxs18 (rw) register accessor: < context switch register, 18<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs18::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs18::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs18`] module"]
#[doc(alias = "ctxs18")]
pub type Ctxs18 = crate::Reg<ctxs18::Ctxs18Spec>;
#[doc = "< context switch register, 18<=53"]
pub mod ctxs18;
#[doc = "ctxs19 (rw) register accessor: < context switch register, 19<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs19::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs19::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs19`] module"]
#[doc(alias = "ctxs19")]
pub type Ctxs19 = crate::Reg<ctxs19::Ctxs19Spec>;
#[doc = "< context switch register, 19<=53"]
pub mod ctxs19;
#[doc = "ctxs20 (rw) register accessor: < context switch register, 20<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs20::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs20::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs20`] module"]
#[doc(alias = "ctxs20")]
pub type Ctxs20 = crate::Reg<ctxs20::Ctxs20Spec>;
#[doc = "< context switch register, 20<=53"]
pub mod ctxs20;
#[doc = "ctxs21 (rw) register accessor: < context switch register, 21<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs21::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs21::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs21`] module"]
#[doc(alias = "ctxs21")]
pub type Ctxs21 = crate::Reg<ctxs21::Ctxs21Spec>;
#[doc = "< context switch register, 21<=53"]
pub mod ctxs21;
#[doc = "ctxs22 (rw) register accessor: < context switch register, 22<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs22::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs22::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs22`] module"]
#[doc(alias = "ctxs22")]
pub type Ctxs22 = crate::Reg<ctxs22::Ctxs22Spec>;
#[doc = "< context switch register, 22<=53"]
pub mod ctxs22;
#[doc = "ctxs23 (rw) register accessor: < context switch register, 23<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs23::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs23::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs23`] module"]
#[doc(alias = "ctxs23")]
pub type Ctxs23 = crate::Reg<ctxs23::Ctxs23Spec>;
#[doc = "< context switch register, 23<=53"]
pub mod ctxs23;
#[doc = "ctxs24 (rw) register accessor: < context switch register, 24<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs24::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs24::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs24`] module"]
#[doc(alias = "ctxs24")]
pub type Ctxs24 = crate::Reg<ctxs24::Ctxs24Spec>;
#[doc = "< context switch register, 24<=53"]
pub mod ctxs24;
#[doc = "ctxs25 (rw) register accessor: < context switch register, 25<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs25::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs25::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs25`] module"]
#[doc(alias = "ctxs25")]
pub type Ctxs25 = crate::Reg<ctxs25::Ctxs25Spec>;
#[doc = "< context switch register, 25<=53"]
pub mod ctxs25;
#[doc = "ctxs26 (rw) register accessor: < context switch register, 26<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs26::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs26::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs26`] module"]
#[doc(alias = "ctxs26")]
pub type Ctxs26 = crate::Reg<ctxs26::Ctxs26Spec>;
#[doc = "< context switch register, 26<=53"]
pub mod ctxs26;
#[doc = "ctxs27 (rw) register accessor: < context switch register, 27<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs27::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs27::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs27`] module"]
#[doc(alias = "ctxs27")]
pub type Ctxs27 = crate::Reg<ctxs27::Ctxs27Spec>;
#[doc = "< context switch register, 27<=53"]
pub mod ctxs27;
#[doc = "ctxs28 (rw) register accessor: < context switch register, 28<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs28::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs28::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs28`] module"]
#[doc(alias = "ctxs28")]
pub type Ctxs28 = crate::Reg<ctxs28::Ctxs28Spec>;
#[doc = "< context switch register, 28<=53"]
pub mod ctxs28;
#[doc = "ctxs29 (rw) register accessor: < context switch register, 29<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs29::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs29::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs29`] module"]
#[doc(alias = "ctxs29")]
pub type Ctxs29 = crate::Reg<ctxs29::Ctxs29Spec>;
#[doc = "< context switch register, 29<=53"]
pub mod ctxs29;
#[doc = "ctxs30 (rw) register accessor: < context switch register, 30<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs30::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs30::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs30`] module"]
#[doc(alias = "ctxs30")]
pub type Ctxs30 = crate::Reg<ctxs30::Ctxs30Spec>;
#[doc = "< context switch register, 30<=53"]
pub mod ctxs30;
#[doc = "ctxs31 (rw) register accessor: < context switch register, 31<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs31::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs31::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs31`] module"]
#[doc(alias = "ctxs31")]
pub type Ctxs31 = crate::Reg<ctxs31::Ctxs31Spec>;
#[doc = "< context switch register, 31<=53"]
pub mod ctxs31;
#[doc = "ctxs32 (rw) register accessor: < context switch register, 32<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs32::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs32::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs32`] module"]
#[doc(alias = "ctxs32")]
pub type Ctxs32 = crate::Reg<ctxs32::Ctxs32Spec>;
#[doc = "< context switch register, 32<=53"]
pub mod ctxs32;
#[doc = "ctxs33 (rw) register accessor: < context switch register, 33<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs33::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs33::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs33`] module"]
#[doc(alias = "ctxs33")]
pub type Ctxs33 = crate::Reg<ctxs33::Ctxs33Spec>;
#[doc = "< context switch register, 33<=53"]
pub mod ctxs33;
#[doc = "ctxs34 (rw) register accessor: < context switch register, 34<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs34::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs34::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs34`] module"]
#[doc(alias = "ctxs34")]
pub type Ctxs34 = crate::Reg<ctxs34::Ctxs34Spec>;
#[doc = "< context switch register, 34<=53"]
pub mod ctxs34;
#[doc = "ctxs35 (rw) register accessor: < context switch register, 35<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs35::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs35::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs35`] module"]
#[doc(alias = "ctxs35")]
pub type Ctxs35 = crate::Reg<ctxs35::Ctxs35Spec>;
#[doc = "< context switch register, 35<=53"]
pub mod ctxs35;
#[doc = "ctxs36 (rw) register accessor: < context switch register, 36<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs36::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs36::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs36`] module"]
#[doc(alias = "ctxs36")]
pub type Ctxs36 = crate::Reg<ctxs36::Ctxs36Spec>;
#[doc = "< context switch register, 36<=53"]
pub mod ctxs36;
#[doc = "ctxs37 (rw) register accessor: < context switch register, 37<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs37::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs37::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs37`] module"]
#[doc(alias = "ctxs37")]
pub type Ctxs37 = crate::Reg<ctxs37::Ctxs37Spec>;
#[doc = "< context switch register, 37<=53"]
pub mod ctxs37;
#[doc = "ctxs38 (rw) register accessor: < context switch register, 38<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs38::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs38::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs38`] module"]
#[doc(alias = "ctxs38")]
pub type Ctxs38 = crate::Reg<ctxs38::Ctxs38Spec>;
#[doc = "< context switch register, 38<=53"]
pub mod ctxs38;
#[doc = "ctxs39 (rw) register accessor: < context switch register, 39<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs39::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs39::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs39`] module"]
#[doc(alias = "ctxs39")]
pub type Ctxs39 = crate::Reg<ctxs39::Ctxs39Spec>;
#[doc = "< context switch register, 39<=53"]
pub mod ctxs39;
#[doc = "ctxs40 (rw) register accessor: < context switch register, 40<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs40::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs40::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs40`] module"]
#[doc(alias = "ctxs40")]
pub type Ctxs40 = crate::Reg<ctxs40::Ctxs40Spec>;
#[doc = "< context switch register, 40<=53"]
pub mod ctxs40;
#[doc = "ctxs41 (rw) register accessor: < context switch register, 41<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs41::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs41::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs41`] module"]
#[doc(alias = "ctxs41")]
pub type Ctxs41 = crate::Reg<ctxs41::Ctxs41Spec>;
#[doc = "< context switch register, 41<=53"]
pub mod ctxs41;
#[doc = "ctxs42 (rw) register accessor: < context switch register, 42<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs42::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs42::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs42`] module"]
#[doc(alias = "ctxs42")]
pub type Ctxs42 = crate::Reg<ctxs42::Ctxs42Spec>;
#[doc = "< context switch register, 42<=53"]
pub mod ctxs42;
#[doc = "ctxs43 (rw) register accessor: < context switch register, 43<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs43::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs43::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs43`] module"]
#[doc(alias = "ctxs43")]
pub type Ctxs43 = crate::Reg<ctxs43::Ctxs43Spec>;
#[doc = "< context switch register, 43<=53"]
pub mod ctxs43;
#[doc = "ctxs44 (rw) register accessor: < context switch register, 44<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs44::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs44::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs44`] module"]
#[doc(alias = "ctxs44")]
pub type Ctxs44 = crate::Reg<ctxs44::Ctxs44Spec>;
#[doc = "< context switch register, 44<=53"]
pub mod ctxs44;
#[doc = "ctxs45 (rw) register accessor: < context switch register, 45<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs45::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs45::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs45`] module"]
#[doc(alias = "ctxs45")]
pub type Ctxs45 = crate::Reg<ctxs45::Ctxs45Spec>;
#[doc = "< context switch register, 45<=53"]
pub mod ctxs45;
#[doc = "ctxs46 (rw) register accessor: < context switch register, 46<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs46::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs46::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs46`] module"]
#[doc(alias = "ctxs46")]
pub type Ctxs46 = crate::Reg<ctxs46::Ctxs46Spec>;
#[doc = "< context switch register, 46<=53"]
pub mod ctxs46;
#[doc = "ctxs47 (rw) register accessor: < context switch register, 47<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs47::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs47::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs47`] module"]
#[doc(alias = "ctxs47")]
pub type Ctxs47 = crate::Reg<ctxs47::Ctxs47Spec>;
#[doc = "< context switch register, 47<=53"]
pub mod ctxs47;
#[doc = "ctxs48 (rw) register accessor: < context switch register, 48<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs48::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs48::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs48`] module"]
#[doc(alias = "ctxs48")]
pub type Ctxs48 = crate::Reg<ctxs48::Ctxs48Spec>;
#[doc = "< context switch register, 48<=53"]
pub mod ctxs48;
#[doc = "ctxs49 (rw) register accessor: < context switch register, 49<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs49::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs49::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs49`] module"]
#[doc(alias = "ctxs49")]
pub type Ctxs49 = crate::Reg<ctxs49::Ctxs49Spec>;
#[doc = "< context switch register, 49<=53"]
pub mod ctxs49;
#[doc = "ctxs50 (rw) register accessor: < context switch register, 50<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs50::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs50::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs50`] module"]
#[doc(alias = "ctxs50")]
pub type Ctxs50 = crate::Reg<ctxs50::Ctxs50Spec>;
#[doc = "< context switch register, 50<=53"]
pub mod ctxs50;
#[doc = "ctxs51 (rw) register accessor: < context switch register, 51<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs51::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs51::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs51`] module"]
#[doc(alias = "ctxs51")]
pub type Ctxs51 = crate::Reg<ctxs51::Ctxs51Spec>;
#[doc = "< context switch register, 51<=53"]
pub mod ctxs51;
#[doc = "ctxs52 (rw) register accessor: < context switch register, 52<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs52::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs52::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs52`] module"]
#[doc(alias = "ctxs52")]
pub type Ctxs52 = crate::Reg<ctxs52::Ctxs52Spec>;
#[doc = "< context switch register, 52<=53"]
pub mod ctxs52;
#[doc = "ctxs53 (rw) register accessor: < context switch register, 53<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs53::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs53::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctxs53`] module"]
#[doc(alias = "ctxs53")]
pub type Ctxs53 = crate::Reg<ctxs53::Ctxs53Spec>;
#[doc = "< context switch register, 53<=53"]
pub mod ctxs53;
#[doc = "do5 (rw) register accessor: < data output register 5\n\nYou can [`read`](crate::Reg::read) this register and get [`do5::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`do5::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@do5`] module"]
#[doc(alias = "do5")]
pub type Do5 = crate::Reg<do5::Do5Spec>;
#[doc = "< data output register 5"]
pub mod do5;
#[doc = "do6 (rw) register accessor: < data output register 6\n\nYou can [`read`](crate::Reg::read) this register and get [`do6::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`do6::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@do6`] module"]
#[doc(alias = "do6")]
pub type Do6 = crate::Reg<do6::Do6Spec>;
#[doc = "< data output register 6"]
pub mod do6;
#[doc = "do7 (rw) register accessor: < data output register 7\n\nYou can [`read`](crate::Reg::read) this register and get [`do7::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`do7::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@do7`] module"]
#[doc(alias = "do7")]
pub type Do7 = crate::Reg<do7::Do7Spec>;
#[doc = "< data output register 7"]
pub mod do7;

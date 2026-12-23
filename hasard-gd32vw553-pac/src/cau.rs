#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ctl: Ctl,
    stat0: Stat0,
    di: Di,
    do_: Do,
    dmaen: Dmaen,
    inten: Inten,
    stat1: Stat1,
    intf: Intf,
    key0h: Key0h,
    key0l: Key0l,
    key1h: Key1h,
    key1l: Key1l,
    key2h: Key2h,
    key2l: Key2l,
    key3h: Key3h,
    key3l: Key3l,
    iv0h: Iv0h,
    iv0l: Iv0l,
    iv1h: Iv1h,
    iv1l: Iv1l,
    gcmccmctxs0: Gcmccmctxs0,
    gcmccmctxs1: Gcmccmctxs1,
    gcmccmctxs2: Gcmccmctxs2,
    gcmccmctxs3: Gcmccmctxs3,
    gcmccmctxs4: Gcmccmctxs4,
    gcmccmctxs5: Gcmccmctxs5,
    gcmccmctxs6: Gcmccmctxs6,
    gcmccmctxs7: Gcmccmctxs7,
    gcmctxs0: Gcmctxs0,
    gcmctxs1: Gcmctxs1,
    gcmctxs2: Gcmctxs2,
    gcmctxs3: Gcmctxs3,
    gcmctxs4: Gcmctxs4,
    gcmctxs5: Gcmctxs5,
    gcmctxs6: Gcmctxs6,
    gcmctxs7: Gcmctxs7,
}
impl RegisterBlock {
    #[doc = "0x00 - < control register"]
    #[inline(always)]
    pub const fn ctl(&self) -> &Ctl {
        &self.ctl
    }
    #[doc = "0x04 - < status register 0"]
    #[inline(always)]
    pub const fn stat0(&self) -> &Stat0 {
        &self.stat0
    }
    #[doc = "0x08 - < data input register"]
    #[inline(always)]
    pub const fn di(&self) -> &Di {
        &self.di
    }
    #[doc = "0x0c - < data output register"]
    #[inline(always)]
    pub const fn do_(&self) -> &Do {
        &self.do_
    }
    #[doc = "0x10 - < DMA enable register"]
    #[inline(always)]
    pub const fn dmaen(&self) -> &Dmaen {
        &self.dmaen
    }
    #[doc = "0x14 - < interrupt enable register"]
    #[inline(always)]
    pub const fn inten(&self) -> &Inten {
        &self.inten
    }
    #[doc = "0x18 - < status register 1"]
    #[inline(always)]
    pub const fn stat1(&self) -> &Stat1 {
        &self.stat1
    }
    #[doc = "0x1c - < interrupt flag register"]
    #[inline(always)]
    pub const fn intf(&self) -> &Intf {
        &self.intf
    }
    #[doc = "0x20 - < key 0 high register"]
    #[inline(always)]
    pub const fn key0h(&self) -> &Key0h {
        &self.key0h
    }
    #[doc = "0x24 - < key 0 low register"]
    #[inline(always)]
    pub const fn key0l(&self) -> &Key0l {
        &self.key0l
    }
    #[doc = "0x28 - < key 1 high register"]
    #[inline(always)]
    pub const fn key1h(&self) -> &Key1h {
        &self.key1h
    }
    #[doc = "0x2c - < key 1 low register"]
    #[inline(always)]
    pub const fn key1l(&self) -> &Key1l {
        &self.key1l
    }
    #[doc = "0x30 - < key 2 high register"]
    #[inline(always)]
    pub const fn key2h(&self) -> &Key2h {
        &self.key2h
    }
    #[doc = "0x34 - < key 2 low register"]
    #[inline(always)]
    pub const fn key2l(&self) -> &Key2l {
        &self.key2l
    }
    #[doc = "0x38 - < key 3 high register"]
    #[inline(always)]
    pub const fn key3h(&self) -> &Key3h {
        &self.key3h
    }
    #[doc = "0x3c - < key 3 low register"]
    #[inline(always)]
    pub const fn key3l(&self) -> &Key3l {
        &self.key3l
    }
    #[doc = "0x40 - < initial vector 0 high register"]
    #[inline(always)]
    pub const fn iv0h(&self) -> &Iv0h {
        &self.iv0h
    }
    #[doc = "0x44 - < initial vector 0 low register"]
    #[inline(always)]
    pub const fn iv0l(&self) -> &Iv0l {
        &self.iv0l
    }
    #[doc = "0x48 - < initial vector 1 high register"]
    #[inline(always)]
    pub const fn iv1h(&self) -> &Iv1h {
        &self.iv1h
    }
    #[doc = "0x4c - < initial vector 1 low register"]
    #[inline(always)]
    pub const fn iv1l(&self) -> &Iv1l {
        &self.iv1l
    }
    #[doc = "0x50 - < GCM or CCM mode context switch register 0"]
    #[inline(always)]
    pub const fn gcmccmctxs0(&self) -> &Gcmccmctxs0 {
        &self.gcmccmctxs0
    }
    #[doc = "0x54 - < GCM or CCM mode context switch register 1"]
    #[inline(always)]
    pub const fn gcmccmctxs1(&self) -> &Gcmccmctxs1 {
        &self.gcmccmctxs1
    }
    #[doc = "0x58 - < GCM or CCM mode context switch register 2"]
    #[inline(always)]
    pub const fn gcmccmctxs2(&self) -> &Gcmccmctxs2 {
        &self.gcmccmctxs2
    }
    #[doc = "0x5c - < GCM or CCM mode context switch register 3"]
    #[inline(always)]
    pub const fn gcmccmctxs3(&self) -> &Gcmccmctxs3 {
        &self.gcmccmctxs3
    }
    #[doc = "0x60 - < GCM or CCM mode context switch register 4"]
    #[inline(always)]
    pub const fn gcmccmctxs4(&self) -> &Gcmccmctxs4 {
        &self.gcmccmctxs4
    }
    #[doc = "0x64 - < GCM or CCM mode context switch register 5"]
    #[inline(always)]
    pub const fn gcmccmctxs5(&self) -> &Gcmccmctxs5 {
        &self.gcmccmctxs5
    }
    #[doc = "0x68 - < GCM or CCM mode context switch register 6"]
    #[inline(always)]
    pub const fn gcmccmctxs6(&self) -> &Gcmccmctxs6 {
        &self.gcmccmctxs6
    }
    #[doc = "0x6c - < GCM or CCM mode context switch register 7"]
    #[inline(always)]
    pub const fn gcmccmctxs7(&self) -> &Gcmccmctxs7 {
        &self.gcmccmctxs7
    }
    #[doc = "0x70 - < GCM mode context switch register 0"]
    #[inline(always)]
    pub const fn gcmctxs0(&self) -> &Gcmctxs0 {
        &self.gcmctxs0
    }
    #[doc = "0x74 - < GCM mode context switch register 1"]
    #[inline(always)]
    pub const fn gcmctxs1(&self) -> &Gcmctxs1 {
        &self.gcmctxs1
    }
    #[doc = "0x78 - < GCM mode context switch register 2"]
    #[inline(always)]
    pub const fn gcmctxs2(&self) -> &Gcmctxs2 {
        &self.gcmctxs2
    }
    #[doc = "0x7c - < GCM mode context switch register 3"]
    #[inline(always)]
    pub const fn gcmctxs3(&self) -> &Gcmctxs3 {
        &self.gcmctxs3
    }
    #[doc = "0x80 - < GCM mode context switch register 4"]
    #[inline(always)]
    pub const fn gcmctxs4(&self) -> &Gcmctxs4 {
        &self.gcmctxs4
    }
    #[doc = "0x84 - < GCM mode context switch register 5"]
    #[inline(always)]
    pub const fn gcmctxs5(&self) -> &Gcmctxs5 {
        &self.gcmctxs5
    }
    #[doc = "0x88 - < GCM mode context switch register 6"]
    #[inline(always)]
    pub const fn gcmctxs6(&self) -> &Gcmctxs6 {
        &self.gcmctxs6
    }
    #[doc = "0x8c - < GCM mode context switch register 7"]
    #[inline(always)]
    pub const fn gcmctxs7(&self) -> &Gcmctxs7 {
        &self.gcmctxs7
    }
}
#[doc = "ctl (rw) register accessor: < control register\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctl`] module"]
#[doc(alias = "ctl")]
pub type Ctl = crate::Reg<ctl::CtlSpec>;
#[doc = "< control register"]
pub mod ctl;
#[doc = "stat0 (rw) register accessor: < status register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`stat0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`stat0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@stat0`] module"]
#[doc(alias = "stat0")]
pub type Stat0 = crate::Reg<stat0::Stat0Spec>;
#[doc = "< status register 0"]
pub mod stat0;
#[doc = "di (rw) register accessor: < data input register\n\nYou can [`read`](crate::Reg::read) this register and get [`di::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`di::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@di`] module"]
#[doc(alias = "di")]
pub type Di = crate::Reg<di::DiSpec>;
#[doc = "< data input register"]
pub mod di;
#[doc = "do (rw) register accessor: < data output register\n\nYou can [`read`](crate::Reg::read) this register and get [`do_::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`do_::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@do_`] module"]
#[doc(alias = "do")]
pub type Do = crate::Reg<do_::DoSpec>;
#[doc = "< data output register"]
pub mod do_;
#[doc = "dmaen (rw) register accessor: < DMA enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`dmaen::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmaen::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dmaen`] module"]
#[doc(alias = "dmaen")]
pub type Dmaen = crate::Reg<dmaen::DmaenSpec>;
#[doc = "< DMA enable register"]
pub mod dmaen;
#[doc = "inten (rw) register accessor: < interrupt enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`inten::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`inten::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@inten`] module"]
#[doc(alias = "inten")]
pub type Inten = crate::Reg<inten::IntenSpec>;
#[doc = "< interrupt enable register"]
pub mod inten;
#[doc = "stat1 (rw) register accessor: < status register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`stat1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`stat1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@stat1`] module"]
#[doc(alias = "stat1")]
pub type Stat1 = crate::Reg<stat1::Stat1Spec>;
#[doc = "< status register 1"]
pub mod stat1;
#[doc = "intf (rw) register accessor: < interrupt flag register\n\nYou can [`read`](crate::Reg::read) this register and get [`intf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`intf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@intf`] module"]
#[doc(alias = "intf")]
pub type Intf = crate::Reg<intf::IntfSpec>;
#[doc = "< interrupt flag register"]
pub mod intf;
#[doc = "key0h (rw) register accessor: < key 0 high register\n\nYou can [`read`](crate::Reg::read) this register and get [`key0h::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`key0h::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@key0h`] module"]
#[doc(alias = "key0h")]
pub type Key0h = crate::Reg<key0h::Key0hSpec>;
#[doc = "< key 0 high register"]
pub mod key0h;
#[doc = "key0l (rw) register accessor: < key 0 low register\n\nYou can [`read`](crate::Reg::read) this register and get [`key0l::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`key0l::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@key0l`] module"]
#[doc(alias = "key0l")]
pub type Key0l = crate::Reg<key0l::Key0lSpec>;
#[doc = "< key 0 low register"]
pub mod key0l;
#[doc = "key1h (rw) register accessor: < key 1 high register\n\nYou can [`read`](crate::Reg::read) this register and get [`key1h::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`key1h::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@key1h`] module"]
#[doc(alias = "key1h")]
pub type Key1h = crate::Reg<key1h::Key1hSpec>;
#[doc = "< key 1 high register"]
pub mod key1h;
#[doc = "key1l (rw) register accessor: < key 1 low register\n\nYou can [`read`](crate::Reg::read) this register and get [`key1l::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`key1l::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@key1l`] module"]
#[doc(alias = "key1l")]
pub type Key1l = crate::Reg<key1l::Key1lSpec>;
#[doc = "< key 1 low register"]
pub mod key1l;
#[doc = "key2h (rw) register accessor: < key 2 high register\n\nYou can [`read`](crate::Reg::read) this register and get [`key2h::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`key2h::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@key2h`] module"]
#[doc(alias = "key2h")]
pub type Key2h = crate::Reg<key2h::Key2hSpec>;
#[doc = "< key 2 high register"]
pub mod key2h;
#[doc = "key2l (rw) register accessor: < key 2 low register\n\nYou can [`read`](crate::Reg::read) this register and get [`key2l::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`key2l::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@key2l`] module"]
#[doc(alias = "key2l")]
pub type Key2l = crate::Reg<key2l::Key2lSpec>;
#[doc = "< key 2 low register"]
pub mod key2l;
#[doc = "key3h (rw) register accessor: < key 3 high register\n\nYou can [`read`](crate::Reg::read) this register and get [`key3h::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`key3h::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@key3h`] module"]
#[doc(alias = "key3h")]
pub type Key3h = crate::Reg<key3h::Key3hSpec>;
#[doc = "< key 3 high register"]
pub mod key3h;
#[doc = "key3l (rw) register accessor: < key 3 low register\n\nYou can [`read`](crate::Reg::read) this register and get [`key3l::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`key3l::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@key3l`] module"]
#[doc(alias = "key3l")]
pub type Key3l = crate::Reg<key3l::Key3lSpec>;
#[doc = "< key 3 low register"]
pub mod key3l;
#[doc = "iv0h (rw) register accessor: < initial vector 0 high register\n\nYou can [`read`](crate::Reg::read) this register and get [`iv0h::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`iv0h::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@iv0h`] module"]
#[doc(alias = "iv0h")]
pub type Iv0h = crate::Reg<iv0h::Iv0hSpec>;
#[doc = "< initial vector 0 high register"]
pub mod iv0h;
#[doc = "iv0l (rw) register accessor: < initial vector 0 low register\n\nYou can [`read`](crate::Reg::read) this register and get [`iv0l::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`iv0l::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@iv0l`] module"]
#[doc(alias = "iv0l")]
pub type Iv0l = crate::Reg<iv0l::Iv0lSpec>;
#[doc = "< initial vector 0 low register"]
pub mod iv0l;
#[doc = "iv1h (rw) register accessor: < initial vector 1 high register\n\nYou can [`read`](crate::Reg::read) this register and get [`iv1h::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`iv1h::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@iv1h`] module"]
#[doc(alias = "iv1h")]
pub type Iv1h = crate::Reg<iv1h::Iv1hSpec>;
#[doc = "< initial vector 1 high register"]
pub mod iv1h;
#[doc = "iv1l (rw) register accessor: < initial vector 1 low register\n\nYou can [`read`](crate::Reg::read) this register and get [`iv1l::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`iv1l::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@iv1l`] module"]
#[doc(alias = "iv1l")]
pub type Iv1l = crate::Reg<iv1l::Iv1lSpec>;
#[doc = "< initial vector 1 low register"]
pub mod iv1l;
#[doc = "gcmccmctxs0 (rw) register accessor: < GCM or CCM mode context switch register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`gcmccmctxs0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gcmccmctxs0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gcmccmctxs0`] module"]
#[doc(alias = "gcmccmctxs0")]
pub type Gcmccmctxs0 = crate::Reg<gcmccmctxs0::Gcmccmctxs0Spec>;
#[doc = "< GCM or CCM mode context switch register 0"]
pub mod gcmccmctxs0;
#[doc = "gcmccmctxs1 (rw) register accessor: < GCM or CCM mode context switch register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`gcmccmctxs1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gcmccmctxs1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gcmccmctxs1`] module"]
#[doc(alias = "gcmccmctxs1")]
pub type Gcmccmctxs1 = crate::Reg<gcmccmctxs1::Gcmccmctxs1Spec>;
#[doc = "< GCM or CCM mode context switch register 1"]
pub mod gcmccmctxs1;
#[doc = "gcmccmctxs2 (rw) register accessor: < GCM or CCM mode context switch register 2\n\nYou can [`read`](crate::Reg::read) this register and get [`gcmccmctxs2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gcmccmctxs2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gcmccmctxs2`] module"]
#[doc(alias = "gcmccmctxs2")]
pub type Gcmccmctxs2 = crate::Reg<gcmccmctxs2::Gcmccmctxs2Spec>;
#[doc = "< GCM or CCM mode context switch register 2"]
pub mod gcmccmctxs2;
#[doc = "gcmccmctxs3 (rw) register accessor: < GCM or CCM mode context switch register 3\n\nYou can [`read`](crate::Reg::read) this register and get [`gcmccmctxs3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gcmccmctxs3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gcmccmctxs3`] module"]
#[doc(alias = "gcmccmctxs3")]
pub type Gcmccmctxs3 = crate::Reg<gcmccmctxs3::Gcmccmctxs3Spec>;
#[doc = "< GCM or CCM mode context switch register 3"]
pub mod gcmccmctxs3;
#[doc = "gcmccmctxs4 (rw) register accessor: < GCM or CCM mode context switch register 4\n\nYou can [`read`](crate::Reg::read) this register and get [`gcmccmctxs4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gcmccmctxs4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gcmccmctxs4`] module"]
#[doc(alias = "gcmccmctxs4")]
pub type Gcmccmctxs4 = crate::Reg<gcmccmctxs4::Gcmccmctxs4Spec>;
#[doc = "< GCM or CCM mode context switch register 4"]
pub mod gcmccmctxs4;
#[doc = "gcmccmctxs5 (rw) register accessor: < GCM or CCM mode context switch register 5\n\nYou can [`read`](crate::Reg::read) this register and get [`gcmccmctxs5::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gcmccmctxs5::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gcmccmctxs5`] module"]
#[doc(alias = "gcmccmctxs5")]
pub type Gcmccmctxs5 = crate::Reg<gcmccmctxs5::Gcmccmctxs5Spec>;
#[doc = "< GCM or CCM mode context switch register 5"]
pub mod gcmccmctxs5;
#[doc = "gcmccmctxs6 (rw) register accessor: < GCM or CCM mode context switch register 6\n\nYou can [`read`](crate::Reg::read) this register and get [`gcmccmctxs6::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gcmccmctxs6::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gcmccmctxs6`] module"]
#[doc(alias = "gcmccmctxs6")]
pub type Gcmccmctxs6 = crate::Reg<gcmccmctxs6::Gcmccmctxs6Spec>;
#[doc = "< GCM or CCM mode context switch register 6"]
pub mod gcmccmctxs6;
#[doc = "gcmccmctxs7 (rw) register accessor: < GCM or CCM mode context switch register 7\n\nYou can [`read`](crate::Reg::read) this register and get [`gcmccmctxs7::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gcmccmctxs7::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gcmccmctxs7`] module"]
#[doc(alias = "gcmccmctxs7")]
pub type Gcmccmctxs7 = crate::Reg<gcmccmctxs7::Gcmccmctxs7Spec>;
#[doc = "< GCM or CCM mode context switch register 7"]
pub mod gcmccmctxs7;
#[doc = "gcmctxs0 (rw) register accessor: < GCM mode context switch register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`gcmctxs0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gcmctxs0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gcmctxs0`] module"]
#[doc(alias = "gcmctxs0")]
pub type Gcmctxs0 = crate::Reg<gcmctxs0::Gcmctxs0Spec>;
#[doc = "< GCM mode context switch register 0"]
pub mod gcmctxs0;
#[doc = "gcmctxs1 (rw) register accessor: < GCM mode context switch register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`gcmctxs1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gcmctxs1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gcmctxs1`] module"]
#[doc(alias = "gcmctxs1")]
pub type Gcmctxs1 = crate::Reg<gcmctxs1::Gcmctxs1Spec>;
#[doc = "< GCM mode context switch register 1"]
pub mod gcmctxs1;
#[doc = "gcmctxs2 (rw) register accessor: < GCM mode context switch register 2\n\nYou can [`read`](crate::Reg::read) this register and get [`gcmctxs2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gcmctxs2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gcmctxs2`] module"]
#[doc(alias = "gcmctxs2")]
pub type Gcmctxs2 = crate::Reg<gcmctxs2::Gcmctxs2Spec>;
#[doc = "< GCM mode context switch register 2"]
pub mod gcmctxs2;
#[doc = "gcmctxs3 (rw) register accessor: < GCM mode context switch register 3\n\nYou can [`read`](crate::Reg::read) this register and get [`gcmctxs3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gcmctxs3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gcmctxs3`] module"]
#[doc(alias = "gcmctxs3")]
pub type Gcmctxs3 = crate::Reg<gcmctxs3::Gcmctxs3Spec>;
#[doc = "< GCM mode context switch register 3"]
pub mod gcmctxs3;
#[doc = "gcmctxs4 (rw) register accessor: < GCM mode context switch register 4\n\nYou can [`read`](crate::Reg::read) this register and get [`gcmctxs4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gcmctxs4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gcmctxs4`] module"]
#[doc(alias = "gcmctxs4")]
pub type Gcmctxs4 = crate::Reg<gcmctxs4::Gcmctxs4Spec>;
#[doc = "< GCM mode context switch register 4"]
pub mod gcmctxs4;
#[doc = "gcmctxs5 (rw) register accessor: < GCM mode context switch register 5\n\nYou can [`read`](crate::Reg::read) this register and get [`gcmctxs5::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gcmctxs5::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gcmctxs5`] module"]
#[doc(alias = "gcmctxs5")]
pub type Gcmctxs5 = crate::Reg<gcmctxs5::Gcmctxs5Spec>;
#[doc = "< GCM mode context switch register 5"]
pub mod gcmctxs5;
#[doc = "gcmctxs6 (rw) register accessor: < GCM mode context switch register 6\n\nYou can [`read`](crate::Reg::read) this register and get [`gcmctxs6::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gcmctxs6::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gcmctxs6`] module"]
#[doc(alias = "gcmctxs6")]
pub type Gcmctxs6 = crate::Reg<gcmctxs6::Gcmctxs6Spec>;
#[doc = "< GCM mode context switch register 6"]
pub mod gcmctxs6;
#[doc = "gcmctxs7 (rw) register accessor: < GCM mode context switch register 7\n\nYou can [`read`](crate::Reg::read) this register and get [`gcmctxs7::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gcmctxs7::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gcmctxs7`] module"]
#[doc(alias = "gcmctxs7")]
pub type Gcmctxs7 = crate::Reg<gcmctxs7::Gcmctxs7Spec>;
#[doc = "< GCM mode context switch register 7"]
pub mod gcmctxs7;

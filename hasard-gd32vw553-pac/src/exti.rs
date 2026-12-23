#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    inten: Inten,
    even: Even,
    rten: Rten,
    ften: Ften,
    swiev: Swiev,
    pd: Pd,
}
impl RegisterBlock {
    #[doc = "0x00 - < interrupt enable register"]
    #[inline(always)]
    pub const fn inten(&self) -> &Inten {
        &self.inten
    }
    #[doc = "0x04 - < event enable register"]
    #[inline(always)]
    pub const fn even(&self) -> &Even {
        &self.even
    }
    #[doc = "0x08 - < rising edge trigger enable register"]
    #[inline(always)]
    pub const fn rten(&self) -> &Rten {
        &self.rten
    }
    #[doc = "0x0c - < falling edge trigger enable register"]
    #[inline(always)]
    pub const fn ften(&self) -> &Ften {
        &self.ften
    }
    #[doc = "0x10 - < software interrupt event register"]
    #[inline(always)]
    pub const fn swiev(&self) -> &Swiev {
        &self.swiev
    }
    #[doc = "0x14 - < pending register"]
    #[inline(always)]
    pub const fn pd(&self) -> &Pd {
        &self.pd
    }
}
#[doc = "inten (rw) register accessor: < interrupt enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`inten::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`inten::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@inten`] module"]
#[doc(alias = "inten")]
pub type Inten = crate::Reg<inten::IntenSpec>;
#[doc = "< interrupt enable register"]
pub mod inten;
#[doc = "even (rw) register accessor: < event enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`even::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`even::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@even`] module"]
#[doc(alias = "even")]
pub type Even = crate::Reg<even::EvenSpec>;
#[doc = "< event enable register"]
pub mod even;
#[doc = "rten (rw) register accessor: < rising edge trigger enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`rten::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rten::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rten`] module"]
#[doc(alias = "rten")]
pub type Rten = crate::Reg<rten::RtenSpec>;
#[doc = "< rising edge trigger enable register"]
pub mod rten;
#[doc = "ften (rw) register accessor: < falling edge trigger enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`ften::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ften::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ften`] module"]
#[doc(alias = "ften")]
pub type Ften = crate::Reg<ften::FtenSpec>;
#[doc = "< falling edge trigger enable register"]
pub mod ften;
#[doc = "swiev (rw) register accessor: < software interrupt event register\n\nYou can [`read`](crate::Reg::read) this register and get [`swiev::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`swiev::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@swiev`] module"]
#[doc(alias = "swiev")]
pub type Swiev = crate::Reg<swiev::SwievSpec>;
#[doc = "< software interrupt event register"]
pub mod swiev;
#[doc = "pd (rw) register accessor: < pending register\n\nYou can [`read`](crate::Reg::read) this register and get [`pd::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pd::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pd`] module"]
#[doc(alias = "pd")]
pub type Pd = crate::Reg<pd::PdSpec>;
#[doc = "< pending register"]
pub mod pd;

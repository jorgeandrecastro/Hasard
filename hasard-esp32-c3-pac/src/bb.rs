#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    _reserved0: [u8; 0x54],
    bbpd_ctrl: BbpdCtrl,
}
impl RegisterBlock {
    #[doc = "0x54 - Baseband control register"]
    #[inline(always)]
    pub const fn bbpd_ctrl(&self) -> &BbpdCtrl {
        &self.bbpd_ctrl
    }
}
#[doc = "BBPD_CTRL (rw) register accessor: Baseband control register\n\nYou can [`read`](crate::Reg::read) this register and get [`bbpd_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bbpd_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bbpd_ctrl`] module"]
#[doc(alias = "BBPD_CTRL")]
pub type BbpdCtrl = crate::Reg<bbpd_ctrl::BbpdCtrlSpec>;
#[doc = "Baseband control register"]
pub mod bbpd_ctrl;

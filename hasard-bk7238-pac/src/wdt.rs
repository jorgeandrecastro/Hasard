#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ctrl_reg: CtrlReg,
}
impl RegisterBlock {
    #[doc = "0x00 - ctrl_reg register"]
    #[inline(always)]
    pub const fn ctrl_reg(&self) -> &CtrlReg {
        &self.ctrl_reg
    }
}
#[doc = "ctrl_reg (rw) register accessor: ctrl_reg register\n\nYou can [`read`](crate::Reg::read) this register and get [`ctrl_reg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctrl_reg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctrl_reg`] module"]
#[doc(alias = "ctrl_reg")]
pub type CtrlReg = crate::Reg<ctrl_reg::CtrlRegSpec>;
#[doc = "ctrl_reg register"]
pub mod ctrl_reg;

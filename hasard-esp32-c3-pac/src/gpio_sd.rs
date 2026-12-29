#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    sigmadelta: [Sigmadelta; 4],
    _reserved1: [u8; 0x10],
    sigmadelta_cg: SigmadeltaCg,
    sigmadelta_misc: SigmadeltaMisc,
    sigmadelta_version: SigmadeltaVersion,
}
impl RegisterBlock {
    #[doc = "0x00..0x10 - Duty Cycle Configure Register of SDM%s"]
    #[inline(always)]
    pub const fn sigmadelta(&self, n: usize) -> &Sigmadelta {
        &self.sigmadelta[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x10 - Duty Cycle Configure Register of SDM%s"]
    #[inline(always)]
    pub fn sigmadelta_iter(&self) -> impl Iterator<Item = &Sigmadelta> {
        self.sigmadelta.iter()
    }
    #[doc = "0x20 - Clock Gating Configure Register"]
    #[inline(always)]
    pub const fn sigmadelta_cg(&self) -> &SigmadeltaCg {
        &self.sigmadelta_cg
    }
    #[doc = "0x24 - MISC Register"]
    #[inline(always)]
    pub const fn sigmadelta_misc(&self) -> &SigmadeltaMisc {
        &self.sigmadelta_misc
    }
    #[doc = "0x28 - Version Control Register"]
    #[inline(always)]
    pub const fn sigmadelta_version(&self) -> &SigmadeltaVersion {
        &self.sigmadelta_version
    }
}
#[doc = "SIGMADELTA (rw) register accessor: Duty Cycle Configure Register of SDM%s\n\nYou can [`read`](crate::Reg::read) this register and get [`sigmadelta::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sigmadelta::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sigmadelta`] module"]
#[doc(alias = "SIGMADELTA")]
pub type Sigmadelta = crate::Reg<sigmadelta::SigmadeltaSpec>;
#[doc = "Duty Cycle Configure Register of SDM%s"]
pub mod sigmadelta;
#[doc = "SIGMADELTA_CG (rw) register accessor: Clock Gating Configure Register\n\nYou can [`read`](crate::Reg::read) this register and get [`sigmadelta_cg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sigmadelta_cg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sigmadelta_cg`] module"]
#[doc(alias = "SIGMADELTA_CG")]
pub type SigmadeltaCg = crate::Reg<sigmadelta_cg::SigmadeltaCgSpec>;
#[doc = "Clock Gating Configure Register"]
pub mod sigmadelta_cg;
#[doc = "SIGMADELTA_MISC (rw) register accessor: MISC Register\n\nYou can [`read`](crate::Reg::read) this register and get [`sigmadelta_misc::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sigmadelta_misc::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sigmadelta_misc`] module"]
#[doc(alias = "SIGMADELTA_MISC")]
pub type SigmadeltaMisc = crate::Reg<sigmadelta_misc::SigmadeltaMiscSpec>;
#[doc = "MISC Register"]
pub mod sigmadelta_misc;
#[doc = "SIGMADELTA_VERSION (rw) register accessor: Version Control Register\n\nYou can [`read`](crate::Reg::read) this register and get [`sigmadelta_version::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sigmadelta_version::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sigmadelta_version`] module"]
#[doc(alias = "SIGMADELTA_VERSION")]
pub type SigmadeltaVersion = crate::Reg<sigmadelta_version::SigmadeltaVersionSpec>;
#[doc = "Version Control Register"]
pub mod sigmadelta_version;

#[doc = "Register `RD_SYS_PART1_DATA0` reader"]
pub type R = crate::R<RdSysPart1Data0Spec>;
#[doc = "Field `SYS_DATA_PART1_0` reader - Stores the zeroth 32 bits of the first part of system data."]
pub type SysDataPart1_0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the zeroth 32 bits of the first part of system data."]
    #[inline(always)]
    pub fn sys_data_part1_0(&self) -> SysDataPart1_0R {
        SysDataPart1_0R::new(self.bits)
    }
}
#[doc = "Register 0 of BLOCK2 (system).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_sys_part1_data0::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdSysPart1Data0Spec;
impl crate::RegisterSpec for RdSysPart1Data0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_sys_part1_data0::R`](R) reader structure"]
impl crate::Readable for RdSysPart1Data0Spec {}
#[doc = "`reset()` method sets RD_SYS_PART1_DATA0 to value 0"]
impl crate::Resettable for RdSysPart1Data0Spec {}

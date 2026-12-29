#[doc = "Register `RD_SYS_PART1_DATA3` reader"]
pub type R = crate::R<RdSysPart1Data3Spec>;
#[doc = "Field `SYS_DATA_PART1_3` reader - Stores the third 32 bits of the first part of system data."]
pub type SysDataPart1_3R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the third 32 bits of the first part of system data."]
    #[inline(always)]
    pub fn sys_data_part1_3(&self) -> SysDataPart1_3R {
        SysDataPart1_3R::new(self.bits)
    }
}
#[doc = "Register 3 of BLOCK2 (system).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_sys_part1_data3::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdSysPart1Data3Spec;
impl crate::RegisterSpec for RdSysPart1Data3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_sys_part1_data3::R`](R) reader structure"]
impl crate::Readable for RdSysPart1Data3Spec {}
#[doc = "`reset()` method sets RD_SYS_PART1_DATA3 to value 0"]
impl crate::Resettable for RdSysPart1Data3Spec {}

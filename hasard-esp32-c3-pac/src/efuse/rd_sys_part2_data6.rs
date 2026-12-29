#[doc = "Register `RD_SYS_PART2_DATA6` reader"]
pub type R = crate::R<RdSysPart2Data6Spec>;
#[doc = "Field `SYS_DATA_PART2_6` reader - Stores the 6th 32 bits of the 2nd part of system data."]
pub type SysDataPart2_6R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the 6th 32 bits of the 2nd part of system data."]
    #[inline(always)]
    pub fn sys_data_part2_6(&self) -> SysDataPart2_6R {
        SysDataPart2_6R::new(self.bits)
    }
}
#[doc = "Register 6 of BLOCK10 (system).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_sys_part2_data6::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdSysPart2Data6Spec;
impl crate::RegisterSpec for RdSysPart2Data6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_sys_part2_data6::R`](R) reader structure"]
impl crate::Readable for RdSysPart2Data6Spec {}
#[doc = "`reset()` method sets RD_SYS_PART2_DATA6 to value 0"]
impl crate::Resettable for RdSysPart2Data6Spec {}

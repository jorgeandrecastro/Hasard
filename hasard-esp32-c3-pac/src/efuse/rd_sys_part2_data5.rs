#[doc = "Register `RD_SYS_PART2_DATA5` reader"]
pub type R = crate::R<RdSysPart2Data5Spec>;
#[doc = "Field `SYS_DATA_PART2_5` reader - Stores the 5th 32 bits of the 2nd part of system data."]
pub type SysDataPart2_5R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the 5th 32 bits of the 2nd part of system data."]
    #[inline(always)]
    pub fn sys_data_part2_5(&self) -> SysDataPart2_5R {
        SysDataPart2_5R::new(self.bits)
    }
}
#[doc = "Register 5 of BLOCK10 (system).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_sys_part2_data5::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdSysPart2Data5Spec;
impl crate::RegisterSpec for RdSysPart2Data5Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_sys_part2_data5::R`](R) reader structure"]
impl crate::Readable for RdSysPart2Data5Spec {}
#[doc = "`reset()` method sets RD_SYS_PART2_DATA5 to value 0"]
impl crate::Resettable for RdSysPart2Data5Spec {}

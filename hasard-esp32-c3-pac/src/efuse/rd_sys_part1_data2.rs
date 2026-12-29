#[doc = "Register `RD_SYS_PART1_DATA2` reader"]
pub type R = crate::R<RdSysPart1Data2Spec>;
#[doc = "Field `SYS_DATA_PART1_2` reader - Stores the second 32 bits of the first part of system data."]
pub type SysDataPart1_2R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the second 32 bits of the first part of system data."]
    #[inline(always)]
    pub fn sys_data_part1_2(&self) -> SysDataPart1_2R {
        SysDataPart1_2R::new(self.bits)
    }
}
#[doc = "Register 2 of BLOCK2 (system).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_sys_part1_data2::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdSysPart1Data2Spec;
impl crate::RegisterSpec for RdSysPart1Data2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_sys_part1_data2::R`](R) reader structure"]
impl crate::Readable for RdSysPart1Data2Spec {}
#[doc = "`reset()` method sets RD_SYS_PART1_DATA2 to value 0"]
impl crate::Resettable for RdSysPart1Data2Spec {}

#[doc = "Register `RD_SYS_PART1_DATA1` reader"]
pub type R = crate::R<RdSysPart1Data1Spec>;
#[doc = "Field `SYS_DATA_PART1_1` reader - Stores the first 32 bits of the first part of system data."]
pub type SysDataPart1_1R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the first 32 bits of the first part of system data."]
    #[inline(always)]
    pub fn sys_data_part1_1(&self) -> SysDataPart1_1R {
        SysDataPart1_1R::new(self.bits)
    }
}
#[doc = "Register 1 of BLOCK2 (system).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_sys_part1_data1::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdSysPart1Data1Spec;
impl crate::RegisterSpec for RdSysPart1Data1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_sys_part1_data1::R`](R) reader structure"]
impl crate::Readable for RdSysPart1Data1Spec {}
#[doc = "`reset()` method sets RD_SYS_PART1_DATA1 to value 0"]
impl crate::Resettable for RdSysPart1Data1Spec {}

#[doc = "Register `RD_SYS_PART1_DATA7` reader"]
pub type R = crate::R<RdSysPart1Data7Spec>;
#[doc = "Field `SYS_DATA_PART1_7` reader - Stores the seventh 32 bits of the first part of system data."]
pub type SysDataPart1_7R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the seventh 32 bits of the first part of system data."]
    #[inline(always)]
    pub fn sys_data_part1_7(&self) -> SysDataPart1_7R {
        SysDataPart1_7R::new(self.bits)
    }
}
#[doc = "Register 7 of BLOCK2 (system).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_sys_part1_data7::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdSysPart1Data7Spec;
impl crate::RegisterSpec for RdSysPart1Data7Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_sys_part1_data7::R`](R) reader structure"]
impl crate::Readable for RdSysPart1Data7Spec {}
#[doc = "`reset()` method sets RD_SYS_PART1_DATA7 to value 0"]
impl crate::Resettable for RdSysPart1Data7Spec {}

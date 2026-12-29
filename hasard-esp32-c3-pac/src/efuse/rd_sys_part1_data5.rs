#[doc = "Register `RD_SYS_PART1_DATA5` reader"]
pub type R = crate::R<RdSysPart1Data5Spec>;
#[doc = "Field `SYS_DATA_PART1_5` reader - Stores the fifth 32 bits of the first part of system data."]
pub type SysDataPart1_5R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the fifth 32 bits of the first part of system data."]
    #[inline(always)]
    pub fn sys_data_part1_5(&self) -> SysDataPart1_5R {
        SysDataPart1_5R::new(self.bits)
    }
}
#[doc = "Register 5 of BLOCK2 (system).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_sys_part1_data5::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdSysPart1Data5Spec;
impl crate::RegisterSpec for RdSysPart1Data5Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_sys_part1_data5::R`](R) reader structure"]
impl crate::Readable for RdSysPart1Data5Spec {}
#[doc = "`reset()` method sets RD_SYS_PART1_DATA5 to value 0"]
impl crate::Resettable for RdSysPart1Data5Spec {}

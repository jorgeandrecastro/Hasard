#[doc = "Register `CORE_0_SP_PC` reader"]
pub type R = crate::R<Core0SpPcSpec>;
#[doc = "Field `CORE_0_SP_PC` reader - reg_core_0_sp_pc"]
pub type Core0SpPcR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - reg_core_0_sp_pc"]
    #[inline(always)]
    pub fn core_0_sp_pc(&self) -> Core0SpPcR {
        Core0SpPcR::new(self.bits)
    }
}
#[doc = "ASSIST_DEBUG_CORE_0_SP_PC_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_sp_pc::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0SpPcSpec;
impl crate::RegisterSpec for Core0SpPcSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_0_sp_pc::R`](R) reader structure"]
impl crate::Readable for Core0SpPcSpec {}
#[doc = "`reset()` method sets CORE_0_SP_PC to value 0"]
impl crate::Resettable for Core0SpPcSpec {}

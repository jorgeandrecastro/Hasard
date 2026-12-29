#[doc = "Register `CORE_0_RCD_PDEBUGPC` reader"]
pub type R = crate::R<Core0RcdPdebugpcSpec>;
#[doc = "Field `CORE_0_RCD_PDEBUGPC` reader - reg_core_0_rcd_pdebugpc"]
pub type Core0RcdPdebugpcR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - reg_core_0_rcd_pdebugpc"]
    #[inline(always)]
    pub fn core_0_rcd_pdebugpc(&self) -> Core0RcdPdebugpcR {
        Core0RcdPdebugpcR::new(self.bits)
    }
}
#[doc = "ASSIST_DEBUG_CORE_0_RCD_PDEBUGPC_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_rcd_pdebugpc::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0RcdPdebugpcSpec;
impl crate::RegisterSpec for Core0RcdPdebugpcSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_0_rcd_pdebugpc::R`](R) reader structure"]
impl crate::Readable for Core0RcdPdebugpcSpec {}
#[doc = "`reset()` method sets CORE_0_RCD_PDEBUGPC to value 0"]
impl crate::Resettable for Core0RcdPdebugpcSpec {}

#[doc = "Register `CORE_0_RCD_PDEBUGSP` reader"]
pub type R = crate::R<Core0RcdPdebugspSpec>;
#[doc = "Field `CORE_0_RCD_PDEBUGSP` reader - reg_core_0_rcd_pdebugsp"]
pub type Core0RcdPdebugspR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - reg_core_0_rcd_pdebugsp"]
    #[inline(always)]
    pub fn core_0_rcd_pdebugsp(&self) -> Core0RcdPdebugspR {
        Core0RcdPdebugspR::new(self.bits)
    }
}
#[doc = "ASSIST_DEBUG_CORE_0_RCD_PDEBUGSP_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_rcd_pdebugsp::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0RcdPdebugspSpec;
impl crate::RegisterSpec for Core0RcdPdebugspSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_0_rcd_pdebugsp::R`](R) reader structure"]
impl crate::Readable for Core0RcdPdebugspSpec {}
#[doc = "`reset()` method sets CORE_0_RCD_PDEBUGSP to value 0"]
impl crate::Resettable for Core0RcdPdebugspSpec {}

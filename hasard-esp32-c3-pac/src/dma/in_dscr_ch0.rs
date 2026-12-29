#[doc = "Register `IN_DSCR_CH0` reader"]
pub type R = crate::R<InDscrCh0Spec>;
#[doc = "Field `INLINK_DSCR` reader - The address of the current inlink descriptor x."]
pub type InlinkDscrR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - The address of the current inlink descriptor x."]
    #[inline(always)]
    pub fn inlink_dscr(&self) -> InlinkDscrR {
        InlinkDscrR::new(self.bits)
    }
}
#[doc = "DMA_IN_DSCR_CH0_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_dscr_ch0::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InDscrCh0Spec;
impl crate::RegisterSpec for InDscrCh0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`in_dscr_ch0::R`](R) reader structure"]
impl crate::Readable for InDscrCh0Spec {}
#[doc = "`reset()` method sets IN_DSCR_CH0 to value 0"]
impl crate::Resettable for InDscrCh0Spec {}

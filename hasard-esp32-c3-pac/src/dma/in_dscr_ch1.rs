#[doc = "Register `IN_DSCR_CH1` reader"]
pub type R = crate::R<InDscrCh1Spec>;
#[doc = "Field `INLINK_DSCR` reader - The address of the current inlink descriptor x."]
pub type InlinkDscrR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - The address of the current inlink descriptor x."]
    #[inline(always)]
    pub fn inlink_dscr(&self) -> InlinkDscrR {
        InlinkDscrR::new(self.bits)
    }
}
#[doc = "DMA_IN_DSCR_CH1_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_dscr_ch1::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InDscrCh1Spec;
impl crate::RegisterSpec for InDscrCh1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`in_dscr_ch1::R`](R) reader structure"]
impl crate::Readable for InDscrCh1Spec {}
#[doc = "`reset()` method sets IN_DSCR_CH1 to value 0"]
impl crate::Resettable for InDscrCh1Spec {}

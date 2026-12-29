#[doc = "Register `IN_DSCR_CH2` reader"]
pub type R = crate::R<InDscrCh2Spec>;
#[doc = "Field `INLINK_DSCR` reader - The address of the current inlink descriptor x."]
pub type InlinkDscrR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - The address of the current inlink descriptor x."]
    #[inline(always)]
    pub fn inlink_dscr(&self) -> InlinkDscrR {
        InlinkDscrR::new(self.bits)
    }
}
#[doc = "DMA_IN_DSCR_CH2_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_dscr_ch2::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InDscrCh2Spec;
impl crate::RegisterSpec for InDscrCh2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`in_dscr_ch2::R`](R) reader structure"]
impl crate::Readable for InDscrCh2Spec {}
#[doc = "`reset()` method sets IN_DSCR_CH2 to value 0"]
impl crate::Resettable for InDscrCh2Spec {}

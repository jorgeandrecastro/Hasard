#[doc = "Register `IN_DSCR_BF1_CH2` reader"]
pub type R = crate::R<InDscrBf1Ch2Spec>;
#[doc = "Field `INLINK_DSCR_BF1` reader - The address of the second-to-last inlink descriptor x-2."]
pub type InlinkDscrBf1R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - The address of the second-to-last inlink descriptor x-2."]
    #[inline(always)]
    pub fn inlink_dscr_bf1(&self) -> InlinkDscrBf1R {
        InlinkDscrBf1R::new(self.bits)
    }
}
#[doc = "DMA_IN_DSCR_BF1_CH2_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_dscr_bf1_ch2::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InDscrBf1Ch2Spec;
impl crate::RegisterSpec for InDscrBf1Ch2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`in_dscr_bf1_ch2::R`](R) reader structure"]
impl crate::Readable for InDscrBf1Ch2Spec {}
#[doc = "`reset()` method sets IN_DSCR_BF1_CH2 to value 0"]
impl crate::Resettable for InDscrBf1Ch2Spec {}

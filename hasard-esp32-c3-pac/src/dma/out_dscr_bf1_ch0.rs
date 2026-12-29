#[doc = "Register `OUT_DSCR_BF1_CH0` reader"]
pub type R = crate::R<OutDscrBf1Ch0Spec>;
#[doc = "Field `OUTLINK_DSCR_BF1` reader - The address of the second-to-last inlink descriptor x-2."]
pub type OutlinkDscrBf1R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - The address of the second-to-last inlink descriptor x-2."]
    #[inline(always)]
    pub fn outlink_dscr_bf1(&self) -> OutlinkDscrBf1R {
        OutlinkDscrBf1R::new(self.bits)
    }
}
#[doc = "DMA_OUT_DSCR_BF1_CH0_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_dscr_bf1_ch0::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct OutDscrBf1Ch0Spec;
impl crate::RegisterSpec for OutDscrBf1Ch0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`out_dscr_bf1_ch0::R`](R) reader structure"]
impl crate::Readable for OutDscrBf1Ch0Spec {}
#[doc = "`reset()` method sets OUT_DSCR_BF1_CH0 to value 0"]
impl crate::Resettable for OutDscrBf1Ch0Spec {}

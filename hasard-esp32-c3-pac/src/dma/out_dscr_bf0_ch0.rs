#[doc = "Register `OUT_DSCR_BF0_CH0` reader"]
pub type R = crate::R<OutDscrBf0Ch0Spec>;
#[doc = "Field `OUTLINK_DSCR_BF0` reader - The address of the last outlink descriptor y-1."]
pub type OutlinkDscrBf0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - The address of the last outlink descriptor y-1."]
    #[inline(always)]
    pub fn outlink_dscr_bf0(&self) -> OutlinkDscrBf0R {
        OutlinkDscrBf0R::new(self.bits)
    }
}
#[doc = "DMA_OUT_DSCR_BF0_CH0_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_dscr_bf0_ch0::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct OutDscrBf0Ch0Spec;
impl crate::RegisterSpec for OutDscrBf0Ch0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`out_dscr_bf0_ch0::R`](R) reader structure"]
impl crate::Readable for OutDscrBf0Ch0Spec {}
#[doc = "`reset()` method sets OUT_DSCR_BF0_CH0 to value 0"]
impl crate::Resettable for OutDscrBf0Ch0Spec {}

#[doc = "Register `OUT_DSCR_CH2` reader"]
pub type R = crate::R<OutDscrCh2Spec>;
#[doc = "Field `OUTLINK_DSCR` reader - The address of the current outlink descriptor y."]
pub type OutlinkDscrR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - The address of the current outlink descriptor y."]
    #[inline(always)]
    pub fn outlink_dscr(&self) -> OutlinkDscrR {
        OutlinkDscrR::new(self.bits)
    }
}
#[doc = "DMA_OUT_DSCR_CH2_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_dscr_ch2::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct OutDscrCh2Spec;
impl crate::RegisterSpec for OutDscrCh2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`out_dscr_ch2::R`](R) reader structure"]
impl crate::Readable for OutDscrCh2Spec {}
#[doc = "`reset()` method sets OUT_DSCR_CH2 to value 0"]
impl crate::Resettable for OutDscrCh2Spec {}

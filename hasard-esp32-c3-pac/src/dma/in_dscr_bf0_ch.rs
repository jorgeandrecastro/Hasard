#[doc = "Register `IN_DSCR_BF0_CH%s` reader"]
pub type R = crate::R<InDscrBf0ChSpec>;
#[doc = "Field `INLINK_DSCR_BF0` reader - The address of the last inlink descriptor x-1."]
pub type InlinkDscrBf0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - The address of the last inlink descriptor x-1."]
    #[inline(always)]
    pub fn inlink_dscr_bf0(&self) -> InlinkDscrBf0R {
        InlinkDscrBf0R::new(self.bits)
    }
}
#[doc = "DMA_IN_DSCR_BF%s_CH%s_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_dscr_bf0_ch::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InDscrBf0ChSpec;
impl crate::RegisterSpec for InDscrBf0ChSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`in_dscr_bf0_ch::R`](R) reader structure"]
impl crate::Readable for InDscrBf0ChSpec {}
#[doc = "`reset()` method sets IN_DSCR_BF0_CH%s to value 0"]
impl crate::Resettable for InDscrBf0ChSpec {}

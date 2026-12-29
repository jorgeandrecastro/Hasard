#[doc = "Register `INT_CLR` writer"]
pub type W = crate::W<IntClrSpec>;
#[doc = "Field `APB_SARADC_THRES1_LOW_INT_CLR` writer - saradc thres1 low interrupt clear"]
pub type ApbSaradcThres1LowIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `APB_SARADC_THRES0_LOW_INT_CLR` writer - saradc thres0 low interrupt clear"]
pub type ApbSaradcThres0LowIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `APB_SARADC_THRES1_HIGH_INT_CLR` writer - saradc thres1 high interrupt clear"]
pub type ApbSaradcThres1HighIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `APB_SARADC_THRES0_HIGH_INT_CLR` writer - saradc thres0 high interrupt clear"]
pub type ApbSaradcThres0HighIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `APB_SARADC2_DONE_INT_CLR` writer - saradc2 done interrupt clear"]
pub type ApbSaradc2DoneIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `APB_SARADC1_DONE_INT_CLR` writer - saradc1 done interrupt clear"]
pub type ApbSaradc1DoneIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 26 - saradc thres1 low interrupt clear"]
    #[inline(always)]
    pub fn apb_saradc_thres1_low_int_clr(&mut self) -> ApbSaradcThres1LowIntClrW<'_, IntClrSpec> {
        ApbSaradcThres1LowIntClrW::new(self, 26)
    }
    #[doc = "Bit 27 - saradc thres0 low interrupt clear"]
    #[inline(always)]
    pub fn apb_saradc_thres0_low_int_clr(&mut self) -> ApbSaradcThres0LowIntClrW<'_, IntClrSpec> {
        ApbSaradcThres0LowIntClrW::new(self, 27)
    }
    #[doc = "Bit 28 - saradc thres1 high interrupt clear"]
    #[inline(always)]
    pub fn apb_saradc_thres1_high_int_clr(&mut self) -> ApbSaradcThres1HighIntClrW<'_, IntClrSpec> {
        ApbSaradcThres1HighIntClrW::new(self, 28)
    }
    #[doc = "Bit 29 - saradc thres0 high interrupt clear"]
    #[inline(always)]
    pub fn apb_saradc_thres0_high_int_clr(&mut self) -> ApbSaradcThres0HighIntClrW<'_, IntClrSpec> {
        ApbSaradcThres0HighIntClrW::new(self, 29)
    }
    #[doc = "Bit 30 - saradc2 done interrupt clear"]
    #[inline(always)]
    pub fn apb_saradc2_done_int_clr(&mut self) -> ApbSaradc2DoneIntClrW<'_, IntClrSpec> {
        ApbSaradc2DoneIntClrW::new(self, 30)
    }
    #[doc = "Bit 31 - saradc1 done interrupt clear"]
    #[inline(always)]
    pub fn apb_saradc1_done_int_clr(&mut self) -> ApbSaradc1DoneIntClrW<'_, IntClrSpec> {
        ApbSaradc1DoneIntClrW::new(self, 31)
    }
}
#[doc = "digital saradc int register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_clr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntClrSpec;
impl crate::RegisterSpec for IntClrSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`int_clr::W`](W) writer structure"]
impl crate::Writable for IntClrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets INT_CLR to value 0"]
impl crate::Resettable for IntClrSpec {}

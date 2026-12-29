#[doc = "Register `SAR_PATT_TAB1` reader"]
pub type R = crate::R<SarPattTab1Spec>;
#[doc = "Register `SAR_PATT_TAB1` writer"]
pub type W = crate::W<SarPattTab1Spec>;
#[doc = "Field `SARADC_SAR_PATT_TAB1` reader - item 0 ~ 3 for pattern table 1 (each item one byte)"]
pub type SaradcSarPattTab1R = crate::FieldReader<u32>;
#[doc = "Field `SARADC_SAR_PATT_TAB1` writer - item 0 ~ 3 for pattern table 1 (each item one byte)"]
pub type SaradcSarPattTab1W<'a, REG> = crate::FieldWriter<'a, REG, 24, u32>;
impl R {
    #[doc = "Bits 0:23 - item 0 ~ 3 for pattern table 1 (each item one byte)"]
    #[inline(always)]
    pub fn saradc_sar_patt_tab1(&self) -> SaradcSarPattTab1R {
        SaradcSarPattTab1R::new(self.bits & 0x00ff_ffff)
    }
}
impl W {
    #[doc = "Bits 0:23 - item 0 ~ 3 for pattern table 1 (each item one byte)"]
    #[inline(always)]
    pub fn saradc_sar_patt_tab1(&mut self) -> SaradcSarPattTab1W<'_, SarPattTab1Spec> {
        SaradcSarPattTab1W::new(self, 0)
    }
}
#[doc = "digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`sar_patt_tab1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sar_patt_tab1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SarPattTab1Spec;
impl crate::RegisterSpec for SarPattTab1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sar_patt_tab1::R`](R) reader structure"]
impl crate::Readable for SarPattTab1Spec {}
#[doc = "`write(|w| ..)` method takes [`sar_patt_tab1::W`](W) writer structure"]
impl crate::Writable for SarPattTab1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SAR_PATT_TAB1 to value 0"]
impl crate::Resettable for SarPattTab1Spec {}

#[doc = "Register `FILTER_CTRL1` reader"]
pub type R = crate::R<FilterCtrl1Spec>;
#[doc = "Register `FILTER_CTRL1` writer"]
pub type W = crate::W<FilterCtrl1Spec>;
#[doc = "Field `APB_SARADC_FILTER_FACTOR1` reader - Factor of saradc filter1"]
pub type ApbSaradcFilterFactor1R = crate::FieldReader;
#[doc = "Field `APB_SARADC_FILTER_FACTOR1` writer - Factor of saradc filter1"]
pub type ApbSaradcFilterFactor1W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `APB_SARADC_FILTER_FACTOR0` reader - Factor of saradc filter0"]
pub type ApbSaradcFilterFactor0R = crate::FieldReader;
#[doc = "Field `APB_SARADC_FILTER_FACTOR0` writer - Factor of saradc filter0"]
pub type ApbSaradcFilterFactor0W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
impl R {
    #[doc = "Bits 26:28 - Factor of saradc filter1"]
    #[inline(always)]
    pub fn apb_saradc_filter_factor1(&self) -> ApbSaradcFilterFactor1R {
        ApbSaradcFilterFactor1R::new(((self.bits >> 26) & 7) as u8)
    }
    #[doc = "Bits 29:31 - Factor of saradc filter0"]
    #[inline(always)]
    pub fn apb_saradc_filter_factor0(&self) -> ApbSaradcFilterFactor0R {
        ApbSaradcFilterFactor0R::new(((self.bits >> 29) & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 26:28 - Factor of saradc filter1"]
    #[inline(always)]
    pub fn apb_saradc_filter_factor1(&mut self) -> ApbSaradcFilterFactor1W<'_, FilterCtrl1Spec> {
        ApbSaradcFilterFactor1W::new(self, 26)
    }
    #[doc = "Bits 29:31 - Factor of saradc filter0"]
    #[inline(always)]
    pub fn apb_saradc_filter_factor0(&mut self) -> ApbSaradcFilterFactor0W<'_, FilterCtrl1Spec> {
        ApbSaradcFilterFactor0W::new(self, 29)
    }
}
#[doc = "digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`filter_ctrl1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`filter_ctrl1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FilterCtrl1Spec;
impl crate::RegisterSpec for FilterCtrl1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`filter_ctrl1::R`](R) reader structure"]
impl crate::Readable for FilterCtrl1Spec {}
#[doc = "`write(|w| ..)` method takes [`filter_ctrl1::W`](W) writer structure"]
impl crate::Writable for FilterCtrl1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FILTER_CTRL1 to value 0"]
impl crate::Resettable for FilterCtrl1Spec {}

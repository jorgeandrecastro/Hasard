#[doc = "Register `FILTER_CTRL0` reader"]
pub type R = crate::R<FilterCtrl0Spec>;
#[doc = "Register `FILTER_CTRL0` writer"]
pub type W = crate::W<FilterCtrl0Spec>;
#[doc = "Field `APB_SARADC_FILTER_CHANNEL1` reader - configure filter1 to adc channel"]
pub type ApbSaradcFilterChannel1R = crate::FieldReader;
#[doc = "Field `APB_SARADC_FILTER_CHANNEL1` writer - configure filter1 to adc channel"]
pub type ApbSaradcFilterChannel1W<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `APB_SARADC_FILTER_CHANNEL0` reader - configure filter0 to adc channel"]
pub type ApbSaradcFilterChannel0R = crate::FieldReader;
#[doc = "Field `APB_SARADC_FILTER_CHANNEL0` writer - configure filter0 to adc channel"]
pub type ApbSaradcFilterChannel0W<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `APB_SARADC_FILTER_RESET` reader - enable apb_adc1_filter"]
pub type ApbSaradcFilterResetR = crate::BitReader;
#[doc = "Field `APB_SARADC_FILTER_RESET` writer - enable apb_adc1_filter"]
pub type ApbSaradcFilterResetW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 18:21 - configure filter1 to adc channel"]
    #[inline(always)]
    pub fn apb_saradc_filter_channel1(&self) -> ApbSaradcFilterChannel1R {
        ApbSaradcFilterChannel1R::new(((self.bits >> 18) & 0x0f) as u8)
    }
    #[doc = "Bits 22:25 - configure filter0 to adc channel"]
    #[inline(always)]
    pub fn apb_saradc_filter_channel0(&self) -> ApbSaradcFilterChannel0R {
        ApbSaradcFilterChannel0R::new(((self.bits >> 22) & 0x0f) as u8)
    }
    #[doc = "Bit 31 - enable apb_adc1_filter"]
    #[inline(always)]
    pub fn apb_saradc_filter_reset(&self) -> ApbSaradcFilterResetR {
        ApbSaradcFilterResetR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 18:21 - configure filter1 to adc channel"]
    #[inline(always)]
    pub fn apb_saradc_filter_channel1(&mut self) -> ApbSaradcFilterChannel1W<'_, FilterCtrl0Spec> {
        ApbSaradcFilterChannel1W::new(self, 18)
    }
    #[doc = "Bits 22:25 - configure filter0 to adc channel"]
    #[inline(always)]
    pub fn apb_saradc_filter_channel0(&mut self) -> ApbSaradcFilterChannel0W<'_, FilterCtrl0Spec> {
        ApbSaradcFilterChannel0W::new(self, 22)
    }
    #[doc = "Bit 31 - enable apb_adc1_filter"]
    #[inline(always)]
    pub fn apb_saradc_filter_reset(&mut self) -> ApbSaradcFilterResetW<'_, FilterCtrl0Spec> {
        ApbSaradcFilterResetW::new(self, 31)
    }
}
#[doc = "digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`filter_ctrl0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`filter_ctrl0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FilterCtrl0Spec;
impl crate::RegisterSpec for FilterCtrl0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`filter_ctrl0::R`](R) reader structure"]
impl crate::Readable for FilterCtrl0Spec {}
#[doc = "`write(|w| ..)` method takes [`filter_ctrl0::W`](W) writer structure"]
impl crate::Writable for FilterCtrl0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FILTER_CTRL0 to value 0x0374_0000"]
impl crate::Resettable for FilterCtrl0Spec {
    const RESET_VALUE: u32 = 0x0374_0000;
}

#[doc = "Register `APB_ADC_INT_MAP` reader"]
pub type R = crate::R<ApbAdcIntMapSpec>;
#[doc = "Register `APB_ADC_INT_MAP` writer"]
pub type W = crate::W<ApbAdcIntMapSpec>;
#[doc = "Field `APB_ADC_INT_MAP` reader - reg_core0_apb_adc_int_map"]
pub type ApbAdcIntMapR = crate::FieldReader;
#[doc = "Field `APB_ADC_INT_MAP` writer - reg_core0_apb_adc_int_map"]
pub type ApbAdcIntMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_apb_adc_int_map"]
    #[inline(always)]
    pub fn apb_adc_int_map(&self) -> ApbAdcIntMapR {
        ApbAdcIntMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_apb_adc_int_map"]
    #[inline(always)]
    pub fn apb_adc_int_map(&mut self) -> ApbAdcIntMapW<'_, ApbAdcIntMapSpec> {
        ApbAdcIntMapW::new(self, 0)
    }
}
#[doc = "adc intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`apb_adc_int_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`apb_adc_int_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ApbAdcIntMapSpec;
impl crate::RegisterSpec for ApbAdcIntMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`apb_adc_int_map::R`](R) reader structure"]
impl crate::Readable for ApbAdcIntMapSpec {}
#[doc = "`write(|w| ..)` method takes [`apb_adc_int_map::W`](W) writer structure"]
impl crate::Writable for ApbAdcIntMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets APB_ADC_INT_MAP to value 0"]
impl crate::Resettable for ApbAdcIntMapSpec {}

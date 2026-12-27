#[doc = "Register `config6` reader"]
pub type R = crate::R<Config6Spec>;
#[doc = "Register `config6` writer"]
pub type W = crate::W<Config6Spec>;
#[doc = "Field `saradc_adc_version` reader - "]
pub type SaradcAdcVersionR = crate::FieldReader<u16>;
#[doc = "Field `saradc_adc_version` writer - "]
pub type SaradcAdcVersionW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `saradc_adc_data_width` reader - "]
pub type SaradcAdcDataWidthR = crate::FieldReader;
#[doc = "Field `saradc_adc_data_width` writer - "]
pub type SaradcAdcDataWidthW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `saradc_adc_fifo_depth` reader - "]
pub type SaradcAdcFifoDepthR = crate::FieldReader;
#[doc = "Field `saradc_adc_fifo_depth` writer - "]
pub type SaradcAdcFifoDepthW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn saradc_adc_version(&self) -> SaradcAdcVersionR {
        SaradcAdcVersionR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn saradc_adc_data_width(&self) -> SaradcAdcDataWidthR {
        SaradcAdcDataWidthR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:23"]
    #[inline(always)]
    pub fn saradc_adc_fifo_depth(&self) -> SaradcAdcFifoDepthR {
        SaradcAdcFifoDepthR::new(((self.bits >> 20) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn saradc_adc_version(&mut self) -> SaradcAdcVersionW<'_, Config6Spec> {
        SaradcAdcVersionW::new(self, 0)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn saradc_adc_data_width(&mut self) -> SaradcAdcDataWidthW<'_, Config6Spec> {
        SaradcAdcDataWidthW::new(self, 16)
    }
    #[doc = "Bits 20:23"]
    #[inline(always)]
    pub fn saradc_adc_fifo_depth(&mut self) -> SaradcAdcFifoDepthW<'_, Config6Spec> {
        SaradcAdcFifoDepthW::new(self, 20)
    }
}
#[doc = "config6 register\n\nYou can [`read`](crate::Reg::read) this register and get [`config6::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`config6::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Config6Spec;
impl crate::RegisterSpec for Config6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`config6::R`](R) reader structure"]
impl crate::Readable for Config6Spec {}
#[doc = "`write(|w| ..)` method takes [`config6::W`](W) writer structure"]
impl crate::Writable for Config6Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets config6 to value 0"]
impl crate::Resettable for Config6Spec {}

#[doc = "Register `config5` reader"]
pub type R = crate::R<Config5Spec>;
#[doc = "Register `config5` writer"]
pub type W = crate::W<Config5Spec>;
#[doc = "Field `saradc_adc_timeout` reader - "]
pub type SaradcAdcTimeoutR = crate::FieldReader<u32>;
#[doc = "Field `saradc_adc_timeout` writer - "]
pub type SaradcAdcTimeoutW<'a, REG> = crate::FieldWriter<'a, REG, 24, u32>;
impl R {
    #[doc = "Bits 0:23"]
    #[inline(always)]
    pub fn saradc_adc_timeout(&self) -> SaradcAdcTimeoutR {
        SaradcAdcTimeoutR::new(self.bits & 0x00ff_ffff)
    }
}
impl W {
    #[doc = "Bits 0:23"]
    #[inline(always)]
    pub fn saradc_adc_timeout(&mut self) -> SaradcAdcTimeoutW<'_, Config5Spec> {
        SaradcAdcTimeoutW::new(self, 0)
    }
}
#[doc = "config5 register\n\nYou can [`read`](crate::Reg::read) this register and get [`config5::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`config5::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Config5Spec;
impl crate::RegisterSpec for Config5Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`config5::R`](R) reader structure"]
impl crate::Readable for Config5Spec {}
#[doc = "`write(|w| ..)` method takes [`config5::W`](W) writer structure"]
impl crate::Writable for Config5Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets config5 to value 0"]
impl crate::Resettable for Config5Spec {}

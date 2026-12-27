#[doc = "Register `config1` reader"]
pub type R = crate::R<Config1Spec>;
#[doc = "Register `config1` writer"]
pub type W = crate::W<Config1Spec>;
#[doc = "Field `saradc_adc_pre_div` reader - "]
pub type SaradcAdcPreDivR = crate::FieldReader;
#[doc = "Field `saradc_adc_pre_div` writer - "]
pub type SaradcAdcPreDivW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `saradc_adc_sample_rate` reader - "]
pub type SaradcAdcSampleRateR = crate::FieldReader;
#[doc = "Field `saradc_adc_sample_rate` writer - "]
pub type SaradcAdcSampleRateW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `saradc_adc_target_nopwd` reader - "]
pub type SaradcAdcTargetNopwdR = crate::BitReader;
#[doc = "Field `saradc_adc_target_nopwd` writer - "]
pub type SaradcAdcTargetNopwdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `saradc_adc_target_num` reader - "]
pub type SaradcAdcTargetNumR = crate::FieldReader<u16>;
#[doc = "Field `saradc_adc_target_num` writer - "]
pub type SaradcAdcTargetNumW<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
impl R {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn saradc_adc_pre_div(&self) -> SaradcAdcPreDivR {
        SaradcAdcPreDivR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn saradc_adc_sample_rate(&self) -> SaradcAdcSampleRateR {
        SaradcAdcSampleRateR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn saradc_adc_target_nopwd(&self) -> SaradcAdcTargetNopwdR {
        SaradcAdcTargetNopwdR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bits 20:31"]
    #[inline(always)]
    pub fn saradc_adc_target_num(&self) -> SaradcAdcTargetNumR {
        SaradcAdcTargetNumR::new(((self.bits >> 20) & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn saradc_adc_pre_div(&mut self) -> SaradcAdcPreDivW<'_, Config1Spec> {
        SaradcAdcPreDivW::new(self, 0)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn saradc_adc_sample_rate(&mut self) -> SaradcAdcSampleRateW<'_, Config1Spec> {
        SaradcAdcSampleRateW::new(self, 8)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn saradc_adc_target_nopwd(&mut self) -> SaradcAdcTargetNopwdW<'_, Config1Spec> {
        SaradcAdcTargetNopwdW::new(self, 19)
    }
    #[doc = "Bits 20:31"]
    #[inline(always)]
    pub fn saradc_adc_target_num(&mut self) -> SaradcAdcTargetNumW<'_, Config1Spec> {
        SaradcAdcTargetNumW::new(self, 20)
    }
}
#[doc = "config1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`config1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`config1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Config1Spec;
impl crate::RegisterSpec for Config1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`config1::R`](R) reader structure"]
impl crate::Readable for Config1Spec {}
#[doc = "`write(|w| ..)` method takes [`config1::W`](W) writer structure"]
impl crate::Writable for Config1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets config1 to value 0"]
impl crate::Resettable for Config1Spec {}

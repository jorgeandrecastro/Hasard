#[doc = "Register `config2` reader"]
pub type R = crate::R<Config2Spec>;
#[doc = "Register `config2` writer"]
pub type W = crate::W<Config2Spec>;
#[doc = "Field `saradc_adc_chnl` reader - "]
pub type SaradcAdcChnlR = crate::FieldReader;
#[doc = "Field `saradc_adc_chnl` writer - "]
pub type SaradcAdcChnlW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `saradc_adc_sum_filter` reader - "]
pub type SaradcAdcSumFilterR = crate::FieldReader;
#[doc = "Field `saradc_adc_sum_filter` writer - "]
pub type SaradcAdcSumFilterW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `saradc_adc_sat_ctrl` reader - "]
pub type SaradcAdcSatCtrlR = crate::FieldReader;
#[doc = "Field `saradc_adc_sat_ctrl` writer - "]
pub type SaradcAdcSatCtrlW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `saradc_adc_sat_enable` reader - "]
pub type SaradcAdcSatEnableR = crate::BitReader;
#[doc = "Field `saradc_adc_sat_enable` writer - "]
pub type SaradcAdcSatEnableW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `saradc_adc_drop_num` reader - "]
pub type SaradcAdcDropNumR = crate::FieldReader;
#[doc = "Field `saradc_adc_drop_num` writer - "]
pub type SaradcAdcDropNumW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn saradc_adc_chnl(&self) -> SaradcAdcChnlR {
        SaradcAdcChnlR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn saradc_adc_sum_filter(&self) -> SaradcAdcSumFilterR {
        SaradcAdcSumFilterR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:18"]
    #[inline(always)]
    pub fn saradc_adc_sat_ctrl(&self) -> SaradcAdcSatCtrlR {
        SaradcAdcSatCtrlR::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn saradc_adc_sat_enable(&self) -> SaradcAdcSatEnableR {
        SaradcAdcSatEnableR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bits 28:31"]
    #[inline(always)]
    pub fn saradc_adc_drop_num(&self) -> SaradcAdcDropNumR {
        SaradcAdcDropNumR::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn saradc_adc_chnl(&mut self) -> SaradcAdcChnlW<'_, Config2Spec> {
        SaradcAdcChnlW::new(self, 0)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn saradc_adc_sum_filter(&mut self) -> SaradcAdcSumFilterW<'_, Config2Spec> {
        SaradcAdcSumFilterW::new(self, 8)
    }
    #[doc = "Bits 16:18"]
    #[inline(always)]
    pub fn saradc_adc_sat_ctrl(&mut self) -> SaradcAdcSatCtrlW<'_, Config2Spec> {
        SaradcAdcSatCtrlW::new(self, 16)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn saradc_adc_sat_enable(&mut self) -> SaradcAdcSatEnableW<'_, Config2Spec> {
        SaradcAdcSatEnableW::new(self, 19)
    }
    #[doc = "Bits 28:31"]
    #[inline(always)]
    pub fn saradc_adc_drop_num(&mut self) -> SaradcAdcDropNumW<'_, Config2Spec> {
        SaradcAdcDropNumW::new(self, 28)
    }
}
#[doc = "config2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`config2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`config2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Config2Spec;
impl crate::RegisterSpec for Config2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`config2::R`](R) reader structure"]
impl crate::Readable for Config2Spec {}
#[doc = "`write(|w| ..)` method takes [`config2::W`](W) writer structure"]
impl crate::Writable for Config2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets config2 to value 0"]
impl crate::Resettable for Config2Spec {}

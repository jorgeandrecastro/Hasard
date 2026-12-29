#[doc = "Register `CTRL2` reader"]
pub type R = crate::R<Ctrl2Spec>;
#[doc = "Register `CTRL2` writer"]
pub type W = crate::W<Ctrl2Spec>;
#[doc = "Field `SARADC_MEAS_NUM_LIMIT` reader - enable max meas num"]
pub type SaradcMeasNumLimitR = crate::BitReader;
#[doc = "Field `SARADC_MEAS_NUM_LIMIT` writer - enable max meas num"]
pub type SaradcMeasNumLimitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SARADC_MAX_MEAS_NUM` reader - max conversion number"]
pub type SaradcMaxMeasNumR = crate::FieldReader;
#[doc = "Field `SARADC_MAX_MEAS_NUM` writer - max conversion number"]
pub type SaradcMaxMeasNumW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `SARADC_SAR1_INV` reader - 1: data to DIG ADC1 CTRL is inverted, otherwise not"]
pub type SaradcSar1InvR = crate::BitReader;
#[doc = "Field `SARADC_SAR1_INV` writer - 1: data to DIG ADC1 CTRL is inverted, otherwise not"]
pub type SaradcSar1InvW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SARADC_SAR2_INV` reader - 1: data to DIG ADC2 CTRL is inverted, otherwise not"]
pub type SaradcSar2InvR = crate::BitReader;
#[doc = "Field `SARADC_SAR2_INV` writer - 1: data to DIG ADC2 CTRL is inverted, otherwise not"]
pub type SaradcSar2InvW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SARADC_TIMER_TARGET` reader - to set saradc timer target"]
pub type SaradcTimerTargetR = crate::FieldReader<u16>;
#[doc = "Field `SARADC_TIMER_TARGET` writer - to set saradc timer target"]
pub type SaradcTimerTargetW<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
#[doc = "Field `SARADC_TIMER_EN` reader - to enable saradc timer trigger"]
pub type SaradcTimerEnR = crate::BitReader;
#[doc = "Field `SARADC_TIMER_EN` writer - to enable saradc timer trigger"]
pub type SaradcTimerEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - enable max meas num"]
    #[inline(always)]
    pub fn saradc_meas_num_limit(&self) -> SaradcMeasNumLimitR {
        SaradcMeasNumLimitR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:8 - max conversion number"]
    #[inline(always)]
    pub fn saradc_max_meas_num(&self) -> SaradcMaxMeasNumR {
        SaradcMaxMeasNumR::new(((self.bits >> 1) & 0xff) as u8)
    }
    #[doc = "Bit 9 - 1: data to DIG ADC1 CTRL is inverted, otherwise not"]
    #[inline(always)]
    pub fn saradc_sar1_inv(&self) -> SaradcSar1InvR {
        SaradcSar1InvR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - 1: data to DIG ADC2 CTRL is inverted, otherwise not"]
    #[inline(always)]
    pub fn saradc_sar2_inv(&self) -> SaradcSar2InvR {
        SaradcSar2InvR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 12:23 - to set saradc timer target"]
    #[inline(always)]
    pub fn saradc_timer_target(&self) -> SaradcTimerTargetR {
        SaradcTimerTargetR::new(((self.bits >> 12) & 0x0fff) as u16)
    }
    #[doc = "Bit 24 - to enable saradc timer trigger"]
    #[inline(always)]
    pub fn saradc_timer_en(&self) -> SaradcTimerEnR {
        SaradcTimerEnR::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - enable max meas num"]
    #[inline(always)]
    pub fn saradc_meas_num_limit(&mut self) -> SaradcMeasNumLimitW<'_, Ctrl2Spec> {
        SaradcMeasNumLimitW::new(self, 0)
    }
    #[doc = "Bits 1:8 - max conversion number"]
    #[inline(always)]
    pub fn saradc_max_meas_num(&mut self) -> SaradcMaxMeasNumW<'_, Ctrl2Spec> {
        SaradcMaxMeasNumW::new(self, 1)
    }
    #[doc = "Bit 9 - 1: data to DIG ADC1 CTRL is inverted, otherwise not"]
    #[inline(always)]
    pub fn saradc_sar1_inv(&mut self) -> SaradcSar1InvW<'_, Ctrl2Spec> {
        SaradcSar1InvW::new(self, 9)
    }
    #[doc = "Bit 10 - 1: data to DIG ADC2 CTRL is inverted, otherwise not"]
    #[inline(always)]
    pub fn saradc_sar2_inv(&mut self) -> SaradcSar2InvW<'_, Ctrl2Spec> {
        SaradcSar2InvW::new(self, 10)
    }
    #[doc = "Bits 12:23 - to set saradc timer target"]
    #[inline(always)]
    pub fn saradc_timer_target(&mut self) -> SaradcTimerTargetW<'_, Ctrl2Spec> {
        SaradcTimerTargetW::new(self, 12)
    }
    #[doc = "Bit 24 - to enable saradc timer trigger"]
    #[inline(always)]
    pub fn saradc_timer_en(&mut self) -> SaradcTimerEnW<'_, Ctrl2Spec> {
        SaradcTimerEnW::new(self, 24)
    }
}
#[doc = "digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`ctrl2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctrl2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctrl2Spec;
impl crate::RegisterSpec for Ctrl2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctrl2::R`](R) reader structure"]
impl crate::Readable for Ctrl2Spec {}
#[doc = "`write(|w| ..)` method takes [`ctrl2::W`](W) writer structure"]
impl crate::Writable for Ctrl2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CTRL2 to value 0xa1fe"]
impl crate::Resettable for Ctrl2Spec {
    const RESET_VALUE: u32 = 0xa1fe;
}

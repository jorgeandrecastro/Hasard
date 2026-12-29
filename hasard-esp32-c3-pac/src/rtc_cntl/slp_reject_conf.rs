#[doc = "Register `SLP_REJECT_CONF` reader"]
pub type R = crate::R<SlpRejectConfSpec>;
#[doc = "Register `SLP_REJECT_CONF` writer"]
pub type W = crate::W<SlpRejectConfSpec>;
#[doc = "Field `SLEEP_REJECT_ENA` reader - sleep reject enable"]
pub type SleepRejectEnaR = crate::FieldReader<u32>;
#[doc = "Field `SLEEP_REJECT_ENA` writer - sleep reject enable"]
pub type SleepRejectEnaW<'a, REG> = crate::FieldWriter<'a, REG, 18, u32>;
#[doc = "Field `LIGHT_SLP_REJECT_EN` reader - enable reject for light sleep"]
pub type LightSlpRejectEnR = crate::BitReader;
#[doc = "Field `LIGHT_SLP_REJECT_EN` writer - enable reject for light sleep"]
pub type LightSlpRejectEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DEEP_SLP_REJECT_EN` reader - enable reject for deep sleep"]
pub type DeepSlpRejectEnR = crate::BitReader;
#[doc = "Field `DEEP_SLP_REJECT_EN` writer - enable reject for deep sleep"]
pub type DeepSlpRejectEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 12:29 - sleep reject enable"]
    #[inline(always)]
    pub fn sleep_reject_ena(&self) -> SleepRejectEnaR {
        SleepRejectEnaR::new((self.bits >> 12) & 0x0003_ffff)
    }
    #[doc = "Bit 30 - enable reject for light sleep"]
    #[inline(always)]
    pub fn light_slp_reject_en(&self) -> LightSlpRejectEnR {
        LightSlpRejectEnR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - enable reject for deep sleep"]
    #[inline(always)]
    pub fn deep_slp_reject_en(&self) -> DeepSlpRejectEnR {
        DeepSlpRejectEnR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 12:29 - sleep reject enable"]
    #[inline(always)]
    pub fn sleep_reject_ena(&mut self) -> SleepRejectEnaW<'_, SlpRejectConfSpec> {
        SleepRejectEnaW::new(self, 12)
    }
    #[doc = "Bit 30 - enable reject for light sleep"]
    #[inline(always)]
    pub fn light_slp_reject_en(&mut self) -> LightSlpRejectEnW<'_, SlpRejectConfSpec> {
        LightSlpRejectEnW::new(self, 30)
    }
    #[doc = "Bit 31 - enable reject for deep sleep"]
    #[inline(always)]
    pub fn deep_slp_reject_en(&mut self) -> DeepSlpRejectEnW<'_, SlpRejectConfSpec> {
        DeepSlpRejectEnW::new(self, 31)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`slp_reject_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`slp_reject_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SlpRejectConfSpec;
impl crate::RegisterSpec for SlpRejectConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`slp_reject_conf::R`](R) reader structure"]
impl crate::Readable for SlpRejectConfSpec {}
#[doc = "`write(|w| ..)` method takes [`slp_reject_conf::W`](W) writer structure"]
impl crate::Writable for SlpRejectConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SLP_REJECT_CONF to value 0"]
impl crate::Resettable for SlpRejectConfSpec {}

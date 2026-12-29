#[doc = "Register `SLP_TIMER0` reader"]
pub type R = crate::R<SlpTimer0Spec>;
#[doc = "Register `SLP_TIMER0` writer"]
pub type W = crate::W<SlpTimer0Spec>;
#[doc = "Field `SLP_VAL_LO` reader - configure the sleep time"]
pub type SlpValLoR = crate::FieldReader<u32>;
#[doc = "Field `SLP_VAL_LO` writer - configure the sleep time"]
pub type SlpValLoW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - configure the sleep time"]
    #[inline(always)]
    pub fn slp_val_lo(&self) -> SlpValLoR {
        SlpValLoR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - configure the sleep time"]
    #[inline(always)]
    pub fn slp_val_lo(&mut self) -> SlpValLoW<'_, SlpTimer0Spec> {
        SlpValLoW::new(self, 0)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`slp_timer0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`slp_timer0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SlpTimer0Spec;
impl crate::RegisterSpec for SlpTimer0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`slp_timer0::R`](R) reader structure"]
impl crate::Readable for SlpTimer0Spec {}
#[doc = "`write(|w| ..)` method takes [`slp_timer0::W`](W) writer structure"]
impl crate::Writable for SlpTimer0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SLP_TIMER0 to value 0"]
impl crate::Resettable for SlpTimer0Spec {}

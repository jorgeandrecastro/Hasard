#[doc = "Register `ctl2` reader"]
pub type R = crate::R<Ctl2Spec>;
#[doc = "Register `ctl2` writer"]
pub type W = crate::W<Ctl2Spec>;
#[doc = "Field `timer0_hold` reader - < hold TIMER0 counter when core is halted"]
pub type Timer0HoldR = crate::BitReader;
#[doc = "Field `timer0_hold` writer - < hold TIMER0 counter when core is halted"]
pub type Timer0HoldW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer15_hold` reader - < hold TIMER15 counter when core is halted"]
pub type Timer15HoldR = crate::BitReader;
#[doc = "Field `timer15_hold` writer - < hold TIMER15 counter when core is halted"]
pub type Timer15HoldW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer16_hold` reader - < hold TIMER16 counter when core is halted"]
pub type Timer16HoldR = crate::BitReader;
#[doc = "Field `timer16_hold` writer - < hold TIMER16 counter when core is halted"]
pub type Timer16HoldW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < hold TIMER0 counter when core is halted"]
    #[inline(always)]
    pub fn timer0_hold(&self) -> Timer0HoldR {
        Timer0HoldR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 23 - < hold TIMER15 counter when core is halted"]
    #[inline(always)]
    pub fn timer15_hold(&self) -> Timer15HoldR {
        Timer15HoldR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - < hold TIMER16 counter when core is halted"]
    #[inline(always)]
    pub fn timer16_hold(&self) -> Timer16HoldR {
        Timer16HoldR::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < hold TIMER0 counter when core is halted"]
    #[inline(always)]
    pub fn timer0_hold(&mut self) -> Timer0HoldW<'_, Ctl2Spec> {
        Timer0HoldW::new(self, 0)
    }
    #[doc = "Bit 23 - < hold TIMER15 counter when core is halted"]
    #[inline(always)]
    pub fn timer15_hold(&mut self) -> Timer15HoldW<'_, Ctl2Spec> {
        Timer15HoldW::new(self, 23)
    }
    #[doc = "Bit 24 - < hold TIMER16 counter when core is halted"]
    #[inline(always)]
    pub fn timer16_hold(&mut self) -> Timer16HoldW<'_, Ctl2Spec> {
        Timer16HoldW::new(self, 24)
    }
}
#[doc = "< DBG control register 2\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctl2Spec;
impl crate::RegisterSpec for Ctl2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctl2::R`](R) reader structure"]
impl crate::Readable for Ctl2Spec {}
#[doc = "`write(|w| ..)` method takes [`ctl2::W`](W) writer structure"]
impl crate::Writable for Ctl2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctl2 to value 0"]
impl crate::Resettable for Ctl2Spec {}

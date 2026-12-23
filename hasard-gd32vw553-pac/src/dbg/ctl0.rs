#[doc = "Register `ctl0` reader"]
pub type R = crate::R<Ctl0Spec>;
#[doc = "Register `ctl0` writer"]
pub type W = crate::W<Ctl0Spec>;
#[doc = "Field `slp_hold` reader - < keep debugger connection during sleep mode"]
pub type SlpHoldR = crate::BitReader;
#[doc = "Field `slp_hold` writer - < keep debugger connection during sleep mode"]
pub type SlpHoldW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dslp_hold` reader - < keep debugger connection during deepsleep mode"]
pub type DslpHoldR = crate::BitReader;
#[doc = "Field `dslp_hold` writer - < keep debugger connection during deepsleep mode"]
pub type DslpHoldW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `stb_hold` reader - < keep debugger connection during standby mode"]
pub type StbHoldR = crate::BitReader;
#[doc = "Field `stb_hold` writer - < keep debugger connection during standby mode"]
pub type StbHoldW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < keep debugger connection during sleep mode"]
    #[inline(always)]
    pub fn slp_hold(&self) -> SlpHoldR {
        SlpHoldR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < keep debugger connection during deepsleep mode"]
    #[inline(always)]
    pub fn dslp_hold(&self) -> DslpHoldR {
        DslpHoldR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < keep debugger connection during standby mode"]
    #[inline(always)]
    pub fn stb_hold(&self) -> StbHoldR {
        StbHoldR::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < keep debugger connection during sleep mode"]
    #[inline(always)]
    pub fn slp_hold(&mut self) -> SlpHoldW<'_, Ctl0Spec> {
        SlpHoldW::new(self, 0)
    }
    #[doc = "Bit 1 - < keep debugger connection during deepsleep mode"]
    #[inline(always)]
    pub fn dslp_hold(&mut self) -> DslpHoldW<'_, Ctl0Spec> {
        DslpHoldW::new(self, 1)
    }
    #[doc = "Bit 2 - < keep debugger connection during standby mode"]
    #[inline(always)]
    pub fn stb_hold(&mut self) -> StbHoldW<'_, Ctl0Spec> {
        StbHoldW::new(self, 2)
    }
}
#[doc = "< DBG control register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctl0Spec;
impl crate::RegisterSpec for Ctl0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctl0::R`](R) reader structure"]
impl crate::Readable for Ctl0Spec {}
#[doc = "`write(|w| ..)` method takes [`ctl0::W`](W) writer structure"]
impl crate::Writable for Ctl0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctl0 to value 0"]
impl crate::Resettable for Ctl0Spec {}

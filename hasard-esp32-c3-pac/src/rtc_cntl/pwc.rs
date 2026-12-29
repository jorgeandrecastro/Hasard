#[doc = "Register `PWC` reader"]
pub type R = crate::R<PwcSpec>;
#[doc = "Register `PWC` writer"]
pub type W = crate::W<PwcSpec>;
#[doc = "Field `PAD_FORCE_HOLD` reader - rtc pad force hold"]
pub type PadForceHoldR = crate::BitReader;
#[doc = "Field `PAD_FORCE_HOLD` writer - rtc pad force hold"]
pub type PadForceHoldW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 21 - rtc pad force hold"]
    #[inline(always)]
    pub fn pad_force_hold(&self) -> PadForceHoldR {
        PadForceHoldR::new(((self.bits >> 21) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 21 - rtc pad force hold"]
    #[inline(always)]
    pub fn pad_force_hold(&mut self) -> PadForceHoldW<'_, PwcSpec> {
        PadForceHoldW::new(self, 21)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwc::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwc::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PwcSpec;
impl crate::RegisterSpec for PwcSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pwc::R`](R) reader structure"]
impl crate::Readable for PwcSpec {}
#[doc = "`write(|w| ..)` method takes [`pwc::W`](W) writer structure"]
impl crate::Writable for PwcSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PWC to value 0"]
impl crate::Resettable for PwcSpec {}

#[doc = "Register `touch_delay` reader"]
pub type R = crate::R<TouchDelaySpec>;
#[doc = "Register `touch_delay` writer"]
pub type W = crate::W<TouchDelaySpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`touch_delay::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`touch_delay::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TouchDelaySpec;
impl crate::RegisterSpec for TouchDelaySpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`touch_delay::R`](R) reader structure"]
impl crate::Readable for TouchDelaySpec {}
#[doc = "`write(|w| ..)` method takes [`touch_delay::W`](W) writer structure"]
impl crate::Writable for TouchDelaySpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets touch_delay to value 0"]
impl crate::Resettable for TouchDelaySpec {}

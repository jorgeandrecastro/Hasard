#[doc = "Register `touch_sleep` reader"]
pub type R = crate::R<TouchSleepSpec>;
#[doc = "Register `touch_sleep` writer"]
pub type W = crate::W<TouchSleepSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`touch_sleep::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`touch_sleep::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TouchSleepSpec;
impl crate::RegisterSpec for TouchSleepSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`touch_sleep::R`](R) reader structure"]
impl crate::Readable for TouchSleepSpec {}
#[doc = "`write(|w| ..)` method takes [`touch_sleep::W`](W) writer structure"]
impl crate::Writable for TouchSleepSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets touch_sleep to value 0"]
impl crate::Resettable for TouchSleepSpec {}

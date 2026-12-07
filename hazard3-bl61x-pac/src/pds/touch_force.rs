#[doc = "Register `touch_force[%s]` reader"]
pub type R = crate::R<TouchForceSpec>;
#[doc = "Register `touch_force[%s]` writer"]
pub type W = crate::W<TouchForceSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`touch_force::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`touch_force::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TouchForceSpec;
impl crate::RegisterSpec for TouchForceSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`touch_force::R`](R) reader structure"]
impl crate::Readable for TouchForceSpec {}
#[doc = "`write(|w| ..)` method takes [`touch_force::W`](W) writer structure"]
impl crate::Writable for TouchForceSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets touch_force[%s] to value 0"]
impl crate::Resettable for TouchForceSpec {}

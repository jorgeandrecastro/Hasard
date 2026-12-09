#[doc = "Register `collision` reader"]
pub type R = crate::R<CollisionSpec>;
#[doc = "Register `collision` writer"]
pub type W = crate::W<CollisionSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Collision time window and maximum retries\n\nYou can [`read`](crate::Reg::read) this register and get [`collision::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`collision::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CollisionSpec;
impl crate::RegisterSpec for CollisionSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`collision::R`](R) reader structure"]
impl crate::Readable for CollisionSpec {}
#[doc = "`write(|w| ..)` method takes [`collision::W`](W) writer structure"]
impl crate::Writable for CollisionSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets collision to value 0"]
impl crate::Resettable for CollisionSpec {}

#[doc = "Register `ctxs18` reader"]
pub type R = crate::R<Ctxs18Spec>;
#[doc = "Register `ctxs18` writer"]
pub type W = crate::W<Ctxs18Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 18<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs18::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs18::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs18Spec;
impl crate::RegisterSpec for Ctxs18Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs18::R`](R) reader structure"]
impl crate::Readable for Ctxs18Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs18::W`](W) writer structure"]
impl crate::Writable for Ctxs18Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs18 to value 0"]
impl crate::Resettable for Ctxs18Spec {}

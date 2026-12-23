#[doc = "Register `ctxs49` reader"]
pub type R = crate::R<Ctxs49Spec>;
#[doc = "Register `ctxs49` writer"]
pub type W = crate::W<Ctxs49Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 49<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs49::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs49::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs49Spec;
impl crate::RegisterSpec for Ctxs49Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs49::R`](R) reader structure"]
impl crate::Readable for Ctxs49Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs49::W`](W) writer structure"]
impl crate::Writable for Ctxs49Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs49 to value 0"]
impl crate::Resettable for Ctxs49Spec {}

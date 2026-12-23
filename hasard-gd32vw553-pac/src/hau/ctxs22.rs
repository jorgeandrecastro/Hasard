#[doc = "Register `ctxs22` reader"]
pub type R = crate::R<Ctxs22Spec>;
#[doc = "Register `ctxs22` writer"]
pub type W = crate::W<Ctxs22Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 22<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs22::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs22::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs22Spec;
impl crate::RegisterSpec for Ctxs22Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs22::R`](R) reader structure"]
impl crate::Readable for Ctxs22Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs22::W`](W) writer structure"]
impl crate::Writable for Ctxs22Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs22 to value 0"]
impl crate::Resettable for Ctxs22Spec {}

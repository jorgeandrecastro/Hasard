#[doc = "Register `ctxs24` reader"]
pub type R = crate::R<Ctxs24Spec>;
#[doc = "Register `ctxs24` writer"]
pub type W = crate::W<Ctxs24Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 24<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs24::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs24::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs24Spec;
impl crate::RegisterSpec for Ctxs24Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs24::R`](R) reader structure"]
impl crate::Readable for Ctxs24Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs24::W`](W) writer structure"]
impl crate::Writable for Ctxs24Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs24 to value 0"]
impl crate::Resettable for Ctxs24Spec {}

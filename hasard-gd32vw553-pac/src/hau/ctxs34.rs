#[doc = "Register `ctxs34` reader"]
pub type R = crate::R<Ctxs34Spec>;
#[doc = "Register `ctxs34` writer"]
pub type W = crate::W<Ctxs34Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 34<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs34::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs34::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs34Spec;
impl crate::RegisterSpec for Ctxs34Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs34::R`](R) reader structure"]
impl crate::Readable for Ctxs34Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs34::W`](W) writer structure"]
impl crate::Writable for Ctxs34Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs34 to value 0"]
impl crate::Resettable for Ctxs34Spec {}

#[doc = "Register `ctxs50` reader"]
pub type R = crate::R<Ctxs50Spec>;
#[doc = "Register `ctxs50` writer"]
pub type W = crate::W<Ctxs50Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 50<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs50::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs50::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs50Spec;
impl crate::RegisterSpec for Ctxs50Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs50::R`](R) reader structure"]
impl crate::Readable for Ctxs50Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs50::W`](W) writer structure"]
impl crate::Writable for Ctxs50Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs50 to value 0"]
impl crate::Resettable for Ctxs50Spec {}

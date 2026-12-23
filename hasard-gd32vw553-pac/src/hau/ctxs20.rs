#[doc = "Register `ctxs20` reader"]
pub type R = crate::R<Ctxs20Spec>;
#[doc = "Register `ctxs20` writer"]
pub type W = crate::W<Ctxs20Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 20<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs20::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs20::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs20Spec;
impl crate::RegisterSpec for Ctxs20Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs20::R`](R) reader structure"]
impl crate::Readable for Ctxs20Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs20::W`](W) writer structure"]
impl crate::Writable for Ctxs20Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs20 to value 0"]
impl crate::Resettable for Ctxs20Spec {}

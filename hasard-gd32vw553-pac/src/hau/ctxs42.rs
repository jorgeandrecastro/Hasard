#[doc = "Register `ctxs42` reader"]
pub type R = crate::R<Ctxs42Spec>;
#[doc = "Register `ctxs42` writer"]
pub type W = crate::W<Ctxs42Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 42<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs42::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs42::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs42Spec;
impl crate::RegisterSpec for Ctxs42Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs42::R`](R) reader structure"]
impl crate::Readable for Ctxs42Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs42::W`](W) writer structure"]
impl crate::Writable for Ctxs42Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs42 to value 0"]
impl crate::Resettable for Ctxs42Spec {}

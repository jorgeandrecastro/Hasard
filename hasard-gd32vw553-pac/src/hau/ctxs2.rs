#[doc = "Register `ctxs2` reader"]
pub type R = crate::R<Ctxs2Spec>;
#[doc = "Register `ctxs2` writer"]
pub type W = crate::W<Ctxs2Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 2<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs2Spec;
impl crate::RegisterSpec for Ctxs2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs2::R`](R) reader structure"]
impl crate::Readable for Ctxs2Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs2::W`](W) writer structure"]
impl crate::Writable for Ctxs2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs2 to value 0"]
impl crate::Resettable for Ctxs2Spec {}

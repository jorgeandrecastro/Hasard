#[doc = "Register `ctxs7` reader"]
pub type R = crate::R<Ctxs7Spec>;
#[doc = "Register `ctxs7` writer"]
pub type W = crate::W<Ctxs7Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 7<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs7::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs7::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs7Spec;
impl crate::RegisterSpec for Ctxs7Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs7::R`](R) reader structure"]
impl crate::Readable for Ctxs7Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs7::W`](W) writer structure"]
impl crate::Writable for Ctxs7Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs7 to value 0"]
impl crate::Resettable for Ctxs7Spec {}

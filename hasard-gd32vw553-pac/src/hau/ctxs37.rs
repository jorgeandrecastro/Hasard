#[doc = "Register `ctxs37` reader"]
pub type R = crate::R<Ctxs37Spec>;
#[doc = "Register `ctxs37` writer"]
pub type W = crate::W<Ctxs37Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 37<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs37::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs37::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs37Spec;
impl crate::RegisterSpec for Ctxs37Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs37::R`](R) reader structure"]
impl crate::Readable for Ctxs37Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs37::W`](W) writer structure"]
impl crate::Writable for Ctxs37Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs37 to value 0"]
impl crate::Resettable for Ctxs37Spec {}

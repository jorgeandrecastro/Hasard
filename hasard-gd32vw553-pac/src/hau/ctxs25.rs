#[doc = "Register `ctxs25` reader"]
pub type R = crate::R<Ctxs25Spec>;
#[doc = "Register `ctxs25` writer"]
pub type W = crate::W<Ctxs25Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 25<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs25::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs25::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs25Spec;
impl crate::RegisterSpec for Ctxs25Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs25::R`](R) reader structure"]
impl crate::Readable for Ctxs25Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs25::W`](W) writer structure"]
impl crate::Writable for Ctxs25Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs25 to value 0"]
impl crate::Resettable for Ctxs25Spec {}

#[doc = "Register `ctxs38` reader"]
pub type R = crate::R<Ctxs38Spec>;
#[doc = "Register `ctxs38` writer"]
pub type W = crate::W<Ctxs38Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 38<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs38::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs38::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs38Spec;
impl crate::RegisterSpec for Ctxs38Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs38::R`](R) reader structure"]
impl crate::Readable for Ctxs38Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs38::W`](W) writer structure"]
impl crate::Writable for Ctxs38Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs38 to value 0"]
impl crate::Resettable for Ctxs38Spec {}

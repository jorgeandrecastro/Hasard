#[doc = "Register `ctxs1` reader"]
pub type R = crate::R<Ctxs1Spec>;
#[doc = "Register `ctxs1` writer"]
pub type W = crate::W<Ctxs1Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 1<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs1Spec;
impl crate::RegisterSpec for Ctxs1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs1::R`](R) reader structure"]
impl crate::Readable for Ctxs1Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs1::W`](W) writer structure"]
impl crate::Writable for Ctxs1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs1 to value 0"]
impl crate::Resettable for Ctxs1Spec {}

#[doc = "Register `ctxs23` reader"]
pub type R = crate::R<Ctxs23Spec>;
#[doc = "Register `ctxs23` writer"]
pub type W = crate::W<Ctxs23Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 23<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs23::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs23::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs23Spec;
impl crate::RegisterSpec for Ctxs23Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs23::R`](R) reader structure"]
impl crate::Readable for Ctxs23Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs23::W`](W) writer structure"]
impl crate::Writable for Ctxs23Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs23 to value 0"]
impl crate::Resettable for Ctxs23Spec {}

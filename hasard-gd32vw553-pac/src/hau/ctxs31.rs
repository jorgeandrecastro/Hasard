#[doc = "Register `ctxs31` reader"]
pub type R = crate::R<Ctxs31Spec>;
#[doc = "Register `ctxs31` writer"]
pub type W = crate::W<Ctxs31Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 31<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs31::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs31::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs31Spec;
impl crate::RegisterSpec for Ctxs31Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs31::R`](R) reader structure"]
impl crate::Readable for Ctxs31Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs31::W`](W) writer structure"]
impl crate::Writable for Ctxs31Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs31 to value 0"]
impl crate::Resettable for Ctxs31Spec {}

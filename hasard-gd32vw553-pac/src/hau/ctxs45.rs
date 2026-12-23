#[doc = "Register `ctxs45` reader"]
pub type R = crate::R<Ctxs45Spec>;
#[doc = "Register `ctxs45` writer"]
pub type W = crate::W<Ctxs45Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 45<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs45::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs45::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs45Spec;
impl crate::RegisterSpec for Ctxs45Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs45::R`](R) reader structure"]
impl crate::Readable for Ctxs45Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs45::W`](W) writer structure"]
impl crate::Writable for Ctxs45Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs45 to value 0"]
impl crate::Resettable for Ctxs45Spec {}

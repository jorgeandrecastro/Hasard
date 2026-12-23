#[doc = "Register `ctxs6` reader"]
pub type R = crate::R<Ctxs6Spec>;
#[doc = "Register `ctxs6` writer"]
pub type W = crate::W<Ctxs6Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 6<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs6::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs6::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs6Spec;
impl crate::RegisterSpec for Ctxs6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs6::R`](R) reader structure"]
impl crate::Readable for Ctxs6Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs6::W`](W) writer structure"]
impl crate::Writable for Ctxs6Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs6 to value 0"]
impl crate::Resettable for Ctxs6Spec {}

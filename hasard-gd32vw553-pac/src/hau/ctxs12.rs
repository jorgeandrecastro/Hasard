#[doc = "Register `ctxs12` reader"]
pub type R = crate::R<Ctxs12Spec>;
#[doc = "Register `ctxs12` writer"]
pub type W = crate::W<Ctxs12Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 12<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs12::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs12::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs12Spec;
impl crate::RegisterSpec for Ctxs12Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs12::R`](R) reader structure"]
impl crate::Readable for Ctxs12Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs12::W`](W) writer structure"]
impl crate::Writable for Ctxs12Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs12 to value 0"]
impl crate::Resettable for Ctxs12Spec {}

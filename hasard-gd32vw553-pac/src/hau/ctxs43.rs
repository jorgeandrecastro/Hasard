#[doc = "Register `ctxs43` reader"]
pub type R = crate::R<Ctxs43Spec>;
#[doc = "Register `ctxs43` writer"]
pub type W = crate::W<Ctxs43Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 43<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs43::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs43::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs43Spec;
impl crate::RegisterSpec for Ctxs43Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs43::R`](R) reader structure"]
impl crate::Readable for Ctxs43Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs43::W`](W) writer structure"]
impl crate::Writable for Ctxs43Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs43 to value 0"]
impl crate::Resettable for Ctxs43Spec {}

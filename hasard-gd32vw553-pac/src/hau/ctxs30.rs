#[doc = "Register `ctxs30` reader"]
pub type R = crate::R<Ctxs30Spec>;
#[doc = "Register `ctxs30` writer"]
pub type W = crate::W<Ctxs30Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 30<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs30::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs30::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs30Spec;
impl crate::RegisterSpec for Ctxs30Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs30::R`](R) reader structure"]
impl crate::Readable for Ctxs30Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs30::W`](W) writer structure"]
impl crate::Writable for Ctxs30Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs30 to value 0"]
impl crate::Resettable for Ctxs30Spec {}

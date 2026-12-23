#[doc = "Register `ctxs16` reader"]
pub type R = crate::R<Ctxs16Spec>;
#[doc = "Register `ctxs16` writer"]
pub type W = crate::W<Ctxs16Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 16<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs16::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs16::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs16Spec;
impl crate::RegisterSpec for Ctxs16Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs16::R`](R) reader structure"]
impl crate::Readable for Ctxs16Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs16::W`](W) writer structure"]
impl crate::Writable for Ctxs16Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs16 to value 0"]
impl crate::Resettable for Ctxs16Spec {}

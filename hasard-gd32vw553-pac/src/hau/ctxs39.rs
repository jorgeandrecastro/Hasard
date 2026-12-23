#[doc = "Register `ctxs39` reader"]
pub type R = crate::R<Ctxs39Spec>;
#[doc = "Register `ctxs39` writer"]
pub type W = crate::W<Ctxs39Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 39<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs39::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs39::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs39Spec;
impl crate::RegisterSpec for Ctxs39Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs39::R`](R) reader structure"]
impl crate::Readable for Ctxs39Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs39::W`](W) writer structure"]
impl crate::Writable for Ctxs39Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs39 to value 0"]
impl crate::Resettable for Ctxs39Spec {}

#[doc = "Register `ctxs15` reader"]
pub type R = crate::R<Ctxs15Spec>;
#[doc = "Register `ctxs15` writer"]
pub type W = crate::W<Ctxs15Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 15<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs15::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs15::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs15Spec;
impl crate::RegisterSpec for Ctxs15Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs15::R`](R) reader structure"]
impl crate::Readable for Ctxs15Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs15::W`](W) writer structure"]
impl crate::Writable for Ctxs15Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs15 to value 0"]
impl crate::Resettable for Ctxs15Spec {}

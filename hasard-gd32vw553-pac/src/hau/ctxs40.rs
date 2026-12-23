#[doc = "Register `ctxs40` reader"]
pub type R = crate::R<Ctxs40Spec>;
#[doc = "Register `ctxs40` writer"]
pub type W = crate::W<Ctxs40Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 40<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs40::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs40::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs40Spec;
impl crate::RegisterSpec for Ctxs40Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs40::R`](R) reader structure"]
impl crate::Readable for Ctxs40Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs40::W`](W) writer structure"]
impl crate::Writable for Ctxs40Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs40 to value 0"]
impl crate::Resettable for Ctxs40Spec {}

#[doc = "Register `ctxs35` reader"]
pub type R = crate::R<Ctxs35Spec>;
#[doc = "Register `ctxs35` writer"]
pub type W = crate::W<Ctxs35Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 35<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs35::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs35::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs35Spec;
impl crate::RegisterSpec for Ctxs35Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs35::R`](R) reader structure"]
impl crate::Readable for Ctxs35Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs35::W`](W) writer structure"]
impl crate::Writable for Ctxs35Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs35 to value 0"]
impl crate::Resettable for Ctxs35Spec {}

#[doc = "Register `ctxs19` reader"]
pub type R = crate::R<Ctxs19Spec>;
#[doc = "Register `ctxs19` writer"]
pub type W = crate::W<Ctxs19Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 19<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs19::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs19::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs19Spec;
impl crate::RegisterSpec for Ctxs19Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs19::R`](R) reader structure"]
impl crate::Readable for Ctxs19Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs19::W`](W) writer structure"]
impl crate::Writable for Ctxs19Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs19 to value 0"]
impl crate::Resettable for Ctxs19Spec {}

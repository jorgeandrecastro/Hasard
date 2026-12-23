#[doc = "Register `ctxs29` reader"]
pub type R = crate::R<Ctxs29Spec>;
#[doc = "Register `ctxs29` writer"]
pub type W = crate::W<Ctxs29Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 29<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs29::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs29::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs29Spec;
impl crate::RegisterSpec for Ctxs29Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs29::R`](R) reader structure"]
impl crate::Readable for Ctxs29Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs29::W`](W) writer structure"]
impl crate::Writable for Ctxs29Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs29 to value 0"]
impl crate::Resettable for Ctxs29Spec {}

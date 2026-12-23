#[doc = "Register `ctxs13` reader"]
pub type R = crate::R<Ctxs13Spec>;
#[doc = "Register `ctxs13` writer"]
pub type W = crate::W<Ctxs13Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 13<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs13::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs13::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs13Spec;
impl crate::RegisterSpec for Ctxs13Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs13::R`](R) reader structure"]
impl crate::Readable for Ctxs13Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs13::W`](W) writer structure"]
impl crate::Writable for Ctxs13Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs13 to value 0"]
impl crate::Resettable for Ctxs13Spec {}

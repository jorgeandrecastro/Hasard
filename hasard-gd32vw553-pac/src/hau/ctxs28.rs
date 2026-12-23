#[doc = "Register `ctxs28` reader"]
pub type R = crate::R<Ctxs28Spec>;
#[doc = "Register `ctxs28` writer"]
pub type W = crate::W<Ctxs28Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 28<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs28::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs28::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs28Spec;
impl crate::RegisterSpec for Ctxs28Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs28::R`](R) reader structure"]
impl crate::Readable for Ctxs28Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs28::W`](W) writer structure"]
impl crate::Writable for Ctxs28Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs28 to value 0"]
impl crate::Resettable for Ctxs28Spec {}

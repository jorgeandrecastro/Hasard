#[doc = "Register `ctxs48` reader"]
pub type R = crate::R<Ctxs48Spec>;
#[doc = "Register `ctxs48` writer"]
pub type W = crate::W<Ctxs48Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 48<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs48::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs48::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs48Spec;
impl crate::RegisterSpec for Ctxs48Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs48::R`](R) reader structure"]
impl crate::Readable for Ctxs48Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs48::W`](W) writer structure"]
impl crate::Writable for Ctxs48Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs48 to value 0"]
impl crate::Resettable for Ctxs48Spec {}

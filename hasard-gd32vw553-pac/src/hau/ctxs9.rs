#[doc = "Register `ctxs9` reader"]
pub type R = crate::R<Ctxs9Spec>;
#[doc = "Register `ctxs9` writer"]
pub type W = crate::W<Ctxs9Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 9<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs9::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs9::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs9Spec;
impl crate::RegisterSpec for Ctxs9Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs9::R`](R) reader structure"]
impl crate::Readable for Ctxs9Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs9::W`](W) writer structure"]
impl crate::Writable for Ctxs9Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs9 to value 0"]
impl crate::Resettable for Ctxs9Spec {}

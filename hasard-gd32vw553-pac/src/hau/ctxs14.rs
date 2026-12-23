#[doc = "Register `ctxs14` reader"]
pub type R = crate::R<Ctxs14Spec>;
#[doc = "Register `ctxs14` writer"]
pub type W = crate::W<Ctxs14Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 14<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs14::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs14::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs14Spec;
impl crate::RegisterSpec for Ctxs14Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs14::R`](R) reader structure"]
impl crate::Readable for Ctxs14Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs14::W`](W) writer structure"]
impl crate::Writable for Ctxs14Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs14 to value 0"]
impl crate::Resettable for Ctxs14Spec {}

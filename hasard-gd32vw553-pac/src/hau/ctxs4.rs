#[doc = "Register `ctxs4` reader"]
pub type R = crate::R<Ctxs4Spec>;
#[doc = "Register `ctxs4` writer"]
pub type W = crate::W<Ctxs4Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 4<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs4Spec;
impl crate::RegisterSpec for Ctxs4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs4::R`](R) reader structure"]
impl crate::Readable for Ctxs4Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs4::W`](W) writer structure"]
impl crate::Writable for Ctxs4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs4 to value 0"]
impl crate::Resettable for Ctxs4Spec {}

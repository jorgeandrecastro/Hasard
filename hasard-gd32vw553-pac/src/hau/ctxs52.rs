#[doc = "Register `ctxs52` reader"]
pub type R = crate::R<Ctxs52Spec>;
#[doc = "Register `ctxs52` writer"]
pub type W = crate::W<Ctxs52Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 52<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs52::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs52::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs52Spec;
impl crate::RegisterSpec for Ctxs52Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs52::R`](R) reader structure"]
impl crate::Readable for Ctxs52Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs52::W`](W) writer structure"]
impl crate::Writable for Ctxs52Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs52 to value 0"]
impl crate::Resettable for Ctxs52Spec {}

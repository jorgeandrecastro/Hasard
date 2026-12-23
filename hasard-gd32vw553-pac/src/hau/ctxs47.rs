#[doc = "Register `ctxs47` reader"]
pub type R = crate::R<Ctxs47Spec>;
#[doc = "Register `ctxs47` writer"]
pub type W = crate::W<Ctxs47Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< context switch register, 47<=53\n\nYou can [`read`](crate::Reg::read) this register and get [`ctxs47::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctxs47::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctxs47Spec;
impl crate::RegisterSpec for Ctxs47Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctxs47::R`](R) reader structure"]
impl crate::Readable for Ctxs47Spec {}
#[doc = "`write(|w| ..)` method takes [`ctxs47::W`](W) writer structure"]
impl crate::Writable for Ctxs47Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctxs47 to value 0"]
impl crate::Resettable for Ctxs47Spec {}

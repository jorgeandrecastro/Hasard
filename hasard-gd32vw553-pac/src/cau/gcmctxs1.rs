#[doc = "Register `gcmctxs1` reader"]
pub type R = crate::R<Gcmctxs1Spec>;
#[doc = "Register `gcmctxs1` writer"]
pub type W = crate::W<Gcmctxs1Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< GCM mode context switch register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`gcmctxs1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gcmctxs1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Gcmctxs1Spec;
impl crate::RegisterSpec for Gcmctxs1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gcmctxs1::R`](R) reader structure"]
impl crate::Readable for Gcmctxs1Spec {}
#[doc = "`write(|w| ..)` method takes [`gcmctxs1::W`](W) writer structure"]
impl crate::Writable for Gcmctxs1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gcmctxs1 to value 0"]
impl crate::Resettable for Gcmctxs1Spec {}

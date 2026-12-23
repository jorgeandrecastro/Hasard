#[doc = "Register `gcmctxs5` reader"]
pub type R = crate::R<Gcmctxs5Spec>;
#[doc = "Register `gcmctxs5` writer"]
pub type W = crate::W<Gcmctxs5Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< GCM mode context switch register 5\n\nYou can [`read`](crate::Reg::read) this register and get [`gcmctxs5::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gcmctxs5::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Gcmctxs5Spec;
impl crate::RegisterSpec for Gcmctxs5Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gcmctxs5::R`](R) reader structure"]
impl crate::Readable for Gcmctxs5Spec {}
#[doc = "`write(|w| ..)` method takes [`gcmctxs5::W`](W) writer structure"]
impl crate::Writable for Gcmctxs5Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gcmctxs5 to value 0"]
impl crate::Resettable for Gcmctxs5Spec {}

#[doc = "Register `gcmctxs7` reader"]
pub type R = crate::R<Gcmctxs7Spec>;
#[doc = "Register `gcmctxs7` writer"]
pub type W = crate::W<Gcmctxs7Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< GCM mode context switch register 7\n\nYou can [`read`](crate::Reg::read) this register and get [`gcmctxs7::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gcmctxs7::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Gcmctxs7Spec;
impl crate::RegisterSpec for Gcmctxs7Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gcmctxs7::R`](R) reader structure"]
impl crate::Readable for Gcmctxs7Spec {}
#[doc = "`write(|w| ..)` method takes [`gcmctxs7::W`](W) writer structure"]
impl crate::Writable for Gcmctxs7Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gcmctxs7 to value 0"]
impl crate::Resettable for Gcmctxs7Spec {}

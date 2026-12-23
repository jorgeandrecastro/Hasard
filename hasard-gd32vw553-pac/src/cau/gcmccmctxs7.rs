#[doc = "Register `gcmccmctxs7` reader"]
pub type R = crate::R<Gcmccmctxs7Spec>;
#[doc = "Register `gcmccmctxs7` writer"]
pub type W = crate::W<Gcmccmctxs7Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< GCM or CCM mode context switch register 7\n\nYou can [`read`](crate::Reg::read) this register and get [`gcmccmctxs7::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gcmccmctxs7::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Gcmccmctxs7Spec;
impl crate::RegisterSpec for Gcmccmctxs7Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gcmccmctxs7::R`](R) reader structure"]
impl crate::Readable for Gcmccmctxs7Spec {}
#[doc = "`write(|w| ..)` method takes [`gcmccmctxs7::W`](W) writer structure"]
impl crate::Writable for Gcmccmctxs7Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gcmccmctxs7 to value 0"]
impl crate::Resettable for Gcmccmctxs7Spec {}

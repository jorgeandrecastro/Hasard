#[doc = "Register `gcmccmctxs6` reader"]
pub type R = crate::R<Gcmccmctxs6Spec>;
#[doc = "Register `gcmccmctxs6` writer"]
pub type W = crate::W<Gcmccmctxs6Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< GCM or CCM mode context switch register 6\n\nYou can [`read`](crate::Reg::read) this register and get [`gcmccmctxs6::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gcmccmctxs6::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Gcmccmctxs6Spec;
impl crate::RegisterSpec for Gcmccmctxs6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gcmccmctxs6::R`](R) reader structure"]
impl crate::Readable for Gcmccmctxs6Spec {}
#[doc = "`write(|w| ..)` method takes [`gcmccmctxs6::W`](W) writer structure"]
impl crate::Writable for Gcmccmctxs6Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gcmccmctxs6 to value 0"]
impl crate::Resettable for Gcmccmctxs6Spec {}

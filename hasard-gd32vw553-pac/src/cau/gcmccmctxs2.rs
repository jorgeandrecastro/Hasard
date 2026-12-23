#[doc = "Register `gcmccmctxs2` reader"]
pub type R = crate::R<Gcmccmctxs2Spec>;
#[doc = "Register `gcmccmctxs2` writer"]
pub type W = crate::W<Gcmccmctxs2Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< GCM or CCM mode context switch register 2\n\nYou can [`read`](crate::Reg::read) this register and get [`gcmccmctxs2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gcmccmctxs2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Gcmccmctxs2Spec;
impl crate::RegisterSpec for Gcmccmctxs2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gcmccmctxs2::R`](R) reader structure"]
impl crate::Readable for Gcmccmctxs2Spec {}
#[doc = "`write(|w| ..)` method takes [`gcmccmctxs2::W`](W) writer structure"]
impl crate::Writable for Gcmccmctxs2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gcmccmctxs2 to value 0"]
impl crate::Resettable for Gcmccmctxs2Spec {}

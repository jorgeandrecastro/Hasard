#[doc = "Register `gcmccmctxs4` reader"]
pub type R = crate::R<Gcmccmctxs4Spec>;
#[doc = "Register `gcmccmctxs4` writer"]
pub type W = crate::W<Gcmccmctxs4Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< GCM or CCM mode context switch register 4\n\nYou can [`read`](crate::Reg::read) this register and get [`gcmccmctxs4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gcmccmctxs4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Gcmccmctxs4Spec;
impl crate::RegisterSpec for Gcmccmctxs4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gcmccmctxs4::R`](R) reader structure"]
impl crate::Readable for Gcmccmctxs4Spec {}
#[doc = "`write(|w| ..)` method takes [`gcmccmctxs4::W`](W) writer structure"]
impl crate::Writable for Gcmccmctxs4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gcmccmctxs4 to value 0"]
impl crate::Resettable for Gcmccmctxs4Spec {}

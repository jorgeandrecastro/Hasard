#[doc = "Register `gcmccmctxs1` reader"]
pub type R = crate::R<Gcmccmctxs1Spec>;
#[doc = "Register `gcmccmctxs1` writer"]
pub type W = crate::W<Gcmccmctxs1Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< GCM or CCM mode context switch register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`gcmccmctxs1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gcmccmctxs1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Gcmccmctxs1Spec;
impl crate::RegisterSpec for Gcmccmctxs1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gcmccmctxs1::R`](R) reader structure"]
impl crate::Readable for Gcmccmctxs1Spec {}
#[doc = "`write(|w| ..)` method takes [`gcmccmctxs1::W`](W) writer structure"]
impl crate::Writable for Gcmccmctxs1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gcmccmctxs1 to value 0"]
impl crate::Resettable for Gcmccmctxs1Spec {}

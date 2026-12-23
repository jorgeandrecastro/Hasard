#[doc = "Register `gcmctxs4` reader"]
pub type R = crate::R<Gcmctxs4Spec>;
#[doc = "Register `gcmctxs4` writer"]
pub type W = crate::W<Gcmctxs4Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< GCM mode context switch register 4\n\nYou can [`read`](crate::Reg::read) this register and get [`gcmctxs4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gcmctxs4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Gcmctxs4Spec;
impl crate::RegisterSpec for Gcmctxs4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gcmctxs4::R`](R) reader structure"]
impl crate::Readable for Gcmctxs4Spec {}
#[doc = "`write(|w| ..)` method takes [`gcmctxs4::W`](W) writer structure"]
impl crate::Writable for Gcmctxs4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gcmctxs4 to value 0"]
impl crate::Resettable for Gcmctxs4Spec {}

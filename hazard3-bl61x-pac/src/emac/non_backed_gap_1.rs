#[doc = "Register `non_backed_gap_1` reader"]
pub type R = crate::R<NonBackedGap1Spec>;
#[doc = "Register `non_backed_gap_1` writer"]
pub type W = crate::W<NonBackedGap1Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Non back-to-back inter-packet gap register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`non_backed_gap_1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`non_backed_gap_1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NonBackedGap1Spec;
impl crate::RegisterSpec for NonBackedGap1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`non_backed_gap_1::R`](R) reader structure"]
impl crate::Readable for NonBackedGap1Spec {}
#[doc = "`write(|w| ..)` method takes [`non_backed_gap_1::W`](W) writer structure"]
impl crate::Writable for NonBackedGap1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets non_backed_gap_1 to value 0"]
impl crate::Resettable for NonBackedGap1Spec {}

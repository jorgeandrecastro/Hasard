#[doc = "Register `non_backed_gap_2` reader"]
pub type R = crate::R<NonBackedGap2Spec>;
#[doc = "Register `non_backed_gap_2` writer"]
pub type W = crate::W<NonBackedGap2Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Non back-to-back inter-packet gap register 2\n\nYou can [`read`](crate::Reg::read) this register and get [`non_backed_gap_2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`non_backed_gap_2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NonBackedGap2Spec;
impl crate::RegisterSpec for NonBackedGap2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`non_backed_gap_2::R`](R) reader structure"]
impl crate::Readable for NonBackedGap2Spec {}
#[doc = "`write(|w| ..)` method takes [`non_backed_gap_2::W`](W) writer structure"]
impl crate::Writable for NonBackedGap2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets non_backed_gap_2 to value 0"]
impl crate::Resettable for NonBackedGap2Spec {}

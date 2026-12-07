#[doc = "Register `tzc_mm_bmx_s1` reader"]
pub type R = crate::R<TzcMmBmxS1Spec>;
#[doc = "Register `tzc_mm_bmx_s1` writer"]
pub type W = crate::W<TzcMmBmxS1Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "tzc_mm_bmx_s1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_mm_bmx_s1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_mm_bmx_s1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TzcMmBmxS1Spec;
impl crate::RegisterSpec for TzcMmBmxS1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tzc_mm_bmx_s1::R`](R) reader structure"]
impl crate::Readable for TzcMmBmxS1Spec {}
#[doc = "`write(|w| ..)` method takes [`tzc_mm_bmx_s1::W`](W) writer structure"]
impl crate::Writable for TzcMmBmxS1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tzc_mm_bmx_s1 to value 0"]
impl crate::Resettable for TzcMmBmxS1Spec {}

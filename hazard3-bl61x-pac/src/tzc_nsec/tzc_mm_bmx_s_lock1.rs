#[doc = "Register `tzc_mm_bmx_s_lock1` reader"]
pub type R = crate::R<TzcMmBmxSLock1Spec>;
#[doc = "Register `tzc_mm_bmx_s_lock1` writer"]
pub type W = crate::W<TzcMmBmxSLock1Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "tzc_mm_bmx_s_lock1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_mm_bmx_s_lock1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_mm_bmx_s_lock1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TzcMmBmxSLock1Spec;
impl crate::RegisterSpec for TzcMmBmxSLock1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tzc_mm_bmx_s_lock1::R`](R) reader structure"]
impl crate::Readable for TzcMmBmxSLock1Spec {}
#[doc = "`write(|w| ..)` method takes [`tzc_mm_bmx_s_lock1::W`](W) writer structure"]
impl crate::Writable for TzcMmBmxSLock1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tzc_mm_bmx_s_lock1 to value 0"]
impl crate::Resettable for TzcMmBmxSLock1Spec {}

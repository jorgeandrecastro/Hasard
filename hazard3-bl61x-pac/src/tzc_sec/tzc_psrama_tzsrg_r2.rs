#[doc = "Register `tzc_psrama_tzsrg_r2` reader"]
pub type R = crate::R<TzcPsramaTzsrgR2Spec>;
#[doc = "Register `tzc_psrama_tzsrg_r2` writer"]
pub type W = crate::W<TzcPsramaTzsrgR2Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "tzc_psrama_tzsrg_r2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_psrama_tzsrg_r2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_psrama_tzsrg_r2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TzcPsramaTzsrgR2Spec;
impl crate::RegisterSpec for TzcPsramaTzsrgR2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tzc_psrama_tzsrg_r2::R`](R) reader structure"]
impl crate::Readable for TzcPsramaTzsrgR2Spec {}
#[doc = "`write(|w| ..)` method takes [`tzc_psrama_tzsrg_r2::W`](W) writer structure"]
impl crate::Writable for TzcPsramaTzsrgR2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tzc_psrama_tzsrg_r2 to value 0"]
impl crate::Resettable for TzcPsramaTzsrgR2Spec {}

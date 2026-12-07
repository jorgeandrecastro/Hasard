#[doc = "Register `tzc_vram_tzsrg_r1` reader"]
pub type R = crate::R<TzcVramTzsrgR1Spec>;
#[doc = "Register `tzc_vram_tzsrg_r1` writer"]
pub type W = crate::W<TzcVramTzsrgR1Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "tzc_vram_tzsrg_r1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_vram_tzsrg_r1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_vram_tzsrg_r1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TzcVramTzsrgR1Spec;
impl crate::RegisterSpec for TzcVramTzsrgR1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tzc_vram_tzsrg_r1::R`](R) reader structure"]
impl crate::Readable for TzcVramTzsrgR1Spec {}
#[doc = "`write(|w| ..)` method takes [`tzc_vram_tzsrg_r1::W`](W) writer structure"]
impl crate::Writable for TzcVramTzsrgR1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tzc_vram_tzsrg_r1 to value 0"]
impl crate::Resettable for TzcVramTzsrgR1Spec {}

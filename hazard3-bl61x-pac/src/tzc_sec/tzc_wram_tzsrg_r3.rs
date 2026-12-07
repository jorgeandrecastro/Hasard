#[doc = "Register `tzc_wram_tzsrg_r3` reader"]
pub type R = crate::R<TzcWramTzsrgR3Spec>;
#[doc = "Register `tzc_wram_tzsrg_r3` writer"]
pub type W = crate::W<TzcWramTzsrgR3Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "tzc_wram_tzsrg_r3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_wram_tzsrg_r3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_wram_tzsrg_r3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TzcWramTzsrgR3Spec;
impl crate::RegisterSpec for TzcWramTzsrgR3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tzc_wram_tzsrg_r3::R`](R) reader structure"]
impl crate::Readable for TzcWramTzsrgR3Spec {}
#[doc = "`write(|w| ..)` method takes [`tzc_wram_tzsrg_r3::W`](W) writer structure"]
impl crate::Writable for TzcWramTzsrgR3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tzc_wram_tzsrg_r3 to value 0"]
impl crate::Resettable for TzcWramTzsrgR3Spec {}

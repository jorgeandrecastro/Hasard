#[doc = "Register `tzc_rom_tzsrg_r3` reader"]
pub type R = crate::R<TzcRomTzsrgR3Spec>;
#[doc = "Register `tzc_rom_tzsrg_r3` writer"]
pub type W = crate::W<TzcRomTzsrgR3Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "tzc_rom_tzsrg_r3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_rom_tzsrg_r3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_rom_tzsrg_r3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TzcRomTzsrgR3Spec;
impl crate::RegisterSpec for TzcRomTzsrgR3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tzc_rom_tzsrg_r3::R`](R) reader structure"]
impl crate::Readable for TzcRomTzsrgR3Spec {}
#[doc = "`write(|w| ..)` method takes [`tzc_rom_tzsrg_r3::W`](W) writer structure"]
impl crate::Writable for TzcRomTzsrgR3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tzc_rom_tzsrg_r3 to value 0"]
impl crate::Resettable for TzcRomTzsrgR3Spec {}

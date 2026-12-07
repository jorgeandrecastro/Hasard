#[doc = "Register `tzc_l2sram_tzsrg_adr_mask` reader"]
pub type R = crate::R<TzcL2sramTzsrgAdrMaskSpec>;
#[doc = "Register `tzc_l2sram_tzsrg_adr_mask` writer"]
pub type W = crate::W<TzcL2sramTzsrgAdrMaskSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "tzc_l2sram_tzsrg_adr_mask register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_l2sram_tzsrg_adr_mask::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_l2sram_tzsrg_adr_mask::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TzcL2sramTzsrgAdrMaskSpec;
impl crate::RegisterSpec for TzcL2sramTzsrgAdrMaskSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tzc_l2sram_tzsrg_adr_mask::R`](R) reader structure"]
impl crate::Readable for TzcL2sramTzsrgAdrMaskSpec {}
#[doc = "`write(|w| ..)` method takes [`tzc_l2sram_tzsrg_adr_mask::W`](W) writer structure"]
impl crate::Writable for TzcL2sramTzsrgAdrMaskSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tzc_l2sram_tzsrg_adr_mask to value 0"]
impl crate::Resettable for TzcL2sramTzsrgAdrMaskSpec {}

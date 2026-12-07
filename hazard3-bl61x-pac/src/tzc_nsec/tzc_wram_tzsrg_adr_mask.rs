#[doc = "Register `tzc_wram_tzsrg_adr_mask` reader"]
pub type R = crate::R<TzcWramTzsrgAdrMaskSpec>;
#[doc = "Register `tzc_wram_tzsrg_adr_mask` writer"]
pub type W = crate::W<TzcWramTzsrgAdrMaskSpec>;
#[doc = "Field `tzc_wram_tzsrg_adr_mask` reader - "]
pub type TzcWramTzsrgAdrMaskR = crate::FieldReader<u16>;
#[doc = "Field `tzc_wram_tzsrg_adr_mask_lock` reader - "]
pub type TzcWramTzsrgAdrMaskLockR = crate::BitReader;
impl R {
    #[doc = "Bits 0:9"]
    #[inline(always)]
    pub fn tzc_wram_tzsrg_adr_mask(&self) -> TzcWramTzsrgAdrMaskR {
        TzcWramTzsrgAdrMaskR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn tzc_wram_tzsrg_adr_mask_lock(&self) -> TzcWramTzsrgAdrMaskLockR {
        TzcWramTzsrgAdrMaskLockR::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {}
#[doc = "tzc_wram_tzsrg_adr_mask register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_wram_tzsrg_adr_mask::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_wram_tzsrg_adr_mask::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TzcWramTzsrgAdrMaskSpec;
impl crate::RegisterSpec for TzcWramTzsrgAdrMaskSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tzc_wram_tzsrg_adr_mask::R`](R) reader structure"]
impl crate::Readable for TzcWramTzsrgAdrMaskSpec {}
#[doc = "`write(|w| ..)` method takes [`tzc_wram_tzsrg_adr_mask::W`](W) writer structure"]
impl crate::Writable for TzcWramTzsrgAdrMaskSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tzc_wram_tzsrg_adr_mask to value 0"]
impl crate::Resettable for TzcWramTzsrgAdrMaskSpec {}

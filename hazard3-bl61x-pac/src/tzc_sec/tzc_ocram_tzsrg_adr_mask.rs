#[doc = "Register `tzc_ocram_tzsrg_adr_mask` reader"]
pub type R = crate::R<TzcOcramTzsrgAdrMaskSpec>;
#[doc = "Register `tzc_ocram_tzsrg_adr_mask` writer"]
pub type W = crate::W<TzcOcramTzsrgAdrMaskSpec>;
#[doc = "Field `tzc_ocram_tzsrg_adr_mask` reader - "]
pub type TzcOcramTzsrgAdrMaskR = crate::FieldReader<u16>;
#[doc = "Field `tzc_ocram_tzsrg_adr_mask` writer - "]
pub type TzcOcramTzsrgAdrMaskW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `tzc_ocram_tzsrg_adr_mask_lock` reader - "]
pub type TzcOcramTzsrgAdrMaskLockR = crate::BitReader;
#[doc = "Field `tzc_ocram_tzsrg_adr_mask_lock` writer - "]
pub type TzcOcramTzsrgAdrMaskLockW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:9"]
    #[inline(always)]
    pub fn tzc_ocram_tzsrg_adr_mask(&self) -> TzcOcramTzsrgAdrMaskR {
        TzcOcramTzsrgAdrMaskR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn tzc_ocram_tzsrg_adr_mask_lock(&self) -> TzcOcramTzsrgAdrMaskLockR {
        TzcOcramTzsrgAdrMaskLockR::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:9"]
    #[inline(always)]
    pub fn tzc_ocram_tzsrg_adr_mask(&mut self) -> TzcOcramTzsrgAdrMaskW<'_, TzcOcramTzsrgAdrMaskSpec> {
        TzcOcramTzsrgAdrMaskW::new(self, 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn tzc_ocram_tzsrg_adr_mask_lock(&mut self) -> TzcOcramTzsrgAdrMaskLockW<'_, TzcOcramTzsrgAdrMaskSpec> {
        TzcOcramTzsrgAdrMaskLockW::new(self, 16)
    }
}
#[doc = "tzc_ocram_tzsrg_adr_mask register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_ocram_tzsrg_adr_mask::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_ocram_tzsrg_adr_mask::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TzcOcramTzsrgAdrMaskSpec;
impl crate::RegisterSpec for TzcOcramTzsrgAdrMaskSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tzc_ocram_tzsrg_adr_mask::R`](R) reader structure"]
impl crate::Readable for TzcOcramTzsrgAdrMaskSpec {}
#[doc = "`write(|w| ..)` method takes [`tzc_ocram_tzsrg_adr_mask::W`](W) writer structure"]
impl crate::Writable for TzcOcramTzsrgAdrMaskSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tzc_ocram_tzsrg_adr_mask to value 0"]
impl crate::Resettable for TzcOcramTzsrgAdrMaskSpec {}

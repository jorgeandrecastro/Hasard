#[doc = "Register `tzc_mm_bmx_tzmid_lock` reader"]
pub type R = crate::R<TzcMmBmxTzmidLockSpec>;
#[doc = "Register `tzc_mm_bmx_tzmid_lock` writer"]
pub type W = crate::W<TzcMmBmxTzmidLockSpec>;
#[doc = "Field `tzc_codec_tzmid_lock` reader - "]
pub type TzcCodecTzmidLockR = crate::BitReader;
#[doc = "Field `tzc_codec_tzmid_lock` writer - "]
pub type TzcCodecTzmidLockW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn tzc_codec_tzmid_lock(&self) -> TzcCodecTzmidLockR {
        TzcCodecTzmidLockR::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn tzc_codec_tzmid_lock(&mut self) -> TzcCodecTzmidLockW<'_, TzcMmBmxTzmidLockSpec> {
        TzcCodecTzmidLockW::new(self, 2)
    }
}
#[doc = "tzc_mm_bmx_tzmid_lock register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_mm_bmx_tzmid_lock::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_mm_bmx_tzmid_lock::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TzcMmBmxTzmidLockSpec;
impl crate::RegisterSpec for TzcMmBmxTzmidLockSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tzc_mm_bmx_tzmid_lock::R`](R) reader structure"]
impl crate::Readable for TzcMmBmxTzmidLockSpec {}
#[doc = "`write(|w| ..)` method takes [`tzc_mm_bmx_tzmid_lock::W`](W) writer structure"]
impl crate::Writable for TzcMmBmxTzmidLockSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tzc_mm_bmx_tzmid_lock to value 0"]
impl crate::Resettable for TzcMmBmxTzmidLockSpec {}

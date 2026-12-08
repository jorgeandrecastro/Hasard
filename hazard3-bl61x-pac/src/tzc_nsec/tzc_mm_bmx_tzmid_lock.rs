#[doc = "Register `tzc_mm_bmx_tzmid_lock` reader"]
pub type R = crate::R<TzcMmBmxTzmidLockSpec>;
#[doc = "Field `tzc_codec_tzmid_lock` reader - "]
pub type TzcCodecTzmidLockR = crate::BitReader;
impl R {
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn tzc_codec_tzmid_lock(&self) -> TzcCodecTzmidLockR {
        TzcCodecTzmidLockR::new(((self.bits >> 2) & 1) != 0)
    }
}
#[doc = "tzc_mm_bmx_tzmid_lock register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_mm_bmx_tzmid_lock::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TzcMmBmxTzmidLockSpec;
impl crate::RegisterSpec for TzcMmBmxTzmidLockSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tzc_mm_bmx_tzmid_lock::R`](R) reader structure"]
impl crate::Readable for TzcMmBmxTzmidLockSpec {}
#[doc = "`reset()` method sets tzc_mm_bmx_tzmid_lock to value 0"]
impl crate::Resettable for TzcMmBmxTzmidLockSpec {}

#[doc = "Register `tzc_mm_bmx_tzmid` reader"]
pub type R = crate::R<TzcMmBmxTzmidSpec>;
#[doc = "Field `tzc_codec_tzmid` reader - "]
pub type TzcCodecTzmidR = crate::BitReader;
#[doc = "Field `tzc_codec_tzmid_sel` reader - "]
pub type TzcCodecTzmidSelR = crate::BitReader;
impl R {
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn tzc_codec_tzmid(&self) -> TzcCodecTzmidR {
        TzcCodecTzmidR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn tzc_codec_tzmid_sel(&self) -> TzcCodecTzmidSelR {
        TzcCodecTzmidSelR::new(((self.bits >> 18) & 1) != 0)
    }
}
#[doc = "tzc_mm_bmx_tzmid register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_mm_bmx_tzmid::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TzcMmBmxTzmidSpec;
impl crate::RegisterSpec for TzcMmBmxTzmidSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tzc_mm_bmx_tzmid::R`](R) reader structure"]
impl crate::Readable for TzcMmBmxTzmidSpec {}
#[doc = "`reset()` method sets tzc_mm_bmx_tzmid to value 0x0004_0000"]
impl crate::Resettable for TzcMmBmxTzmidSpec {
    const RESET_VALUE: u32 = 0x0004_0000;
}

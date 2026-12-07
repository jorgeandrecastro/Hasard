#[doc = "Register `tzc_mm_bmx_tzmid` reader"]
pub type R = crate::R<TzcMmBmxTzmidSpec>;
#[doc = "Register `tzc_mm_bmx_tzmid` writer"]
pub type W = crate::W<TzcMmBmxTzmidSpec>;
#[doc = "Field `tzc_codec_tzmid` reader - "]
pub type TzcCodecTzmidR = crate::BitReader;
#[doc = "Field `tzc_codec_tzmid` writer - "]
pub type TzcCodecTzmidW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tzc_codec_tzmid_sel` reader - "]
pub type TzcCodecTzmidSelR = crate::BitReader;
#[doc = "Field `tzc_codec_tzmid_sel` writer - "]
pub type TzcCodecTzmidSelW<'a, REG> = crate::BitWriter<'a, REG>;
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
impl W {
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn tzc_codec_tzmid(&mut self) -> TzcCodecTzmidW<'_, TzcMmBmxTzmidSpec> {
        TzcCodecTzmidW::new(self, 2)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn tzc_codec_tzmid_sel(&mut self) -> TzcCodecTzmidSelW<'_, TzcMmBmxTzmidSpec> {
        TzcCodecTzmidSelW::new(self, 18)
    }
}
#[doc = "tzc_mm_bmx_tzmid register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_mm_bmx_tzmid::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_mm_bmx_tzmid::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TzcMmBmxTzmidSpec;
impl crate::RegisterSpec for TzcMmBmxTzmidSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tzc_mm_bmx_tzmid::R`](R) reader structure"]
impl crate::Readable for TzcMmBmxTzmidSpec {}
#[doc = "`write(|w| ..)` method takes [`tzc_mm_bmx_tzmid::W`](W) writer structure"]
impl crate::Writable for TzcMmBmxTzmidSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tzc_mm_bmx_tzmid to value 0x0004_0000"]
impl crate::Resettable for TzcMmBmxTzmidSpec {
    const RESET_VALUE: u32 = 0x0004_0000;
}

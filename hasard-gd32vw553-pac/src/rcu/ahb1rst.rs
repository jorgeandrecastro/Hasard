#[doc = "Register `ahb1rst` reader"]
pub type R = crate::R<Ahb1rstSpec>;
#[doc = "Register `ahb1rst` writer"]
pub type W = crate::W<Ahb1rstSpec>;
#[doc = "Field `parst` reader - < GPIO port A reset"]
pub type ParstR = crate::BitReader;
#[doc = "Field `parst` writer - < GPIO port A reset"]
pub type ParstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pbrst` reader - < GPIO port B reset"]
pub type PbrstR = crate::BitReader;
#[doc = "Field `pbrst` writer - < GPIO port B reset"]
pub type PbrstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pcrst` reader - < GPIO port C reset"]
pub type PcrstR = crate::BitReader;
#[doc = "Field `pcrst` writer - < GPIO port C reset"]
pub type PcrstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `crcrst` reader - < CRC reset"]
pub type CrcrstR = crate::BitReader;
#[doc = "Field `crcrst` writer - < CRC reset"]
pub type CrcrstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wifirst` reader - < WIFI reset"]
pub type WifirstR = crate::BitReader;
#[doc = "Field `wifirst` writer - < WIFI reset"]
pub type WifirstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dmarst` reader - < DMA reset"]
pub type DmarstR = crate::BitReader;
#[doc = "Field `dmarst` writer - < DMA reset"]
pub type DmarstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `blerst` reader - < Blue tooth reset"]
pub type BlerstR = crate::BitReader;
#[doc = "Field `blerst` writer - < Blue tooth reset"]
pub type BlerstW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < GPIO port A reset"]
    #[inline(always)]
    pub fn parst(&self) -> ParstR {
        ParstR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < GPIO port B reset"]
    #[inline(always)]
    pub fn pbrst(&self) -> PbrstR {
        PbrstR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < GPIO port C reset"]
    #[inline(always)]
    pub fn pcrst(&self) -> PcrstR {
        PcrstR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 12 - < CRC reset"]
    #[inline(always)]
    pub fn crcrst(&self) -> CrcrstR {
        CrcrstR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - < WIFI reset"]
    #[inline(always)]
    pub fn wifirst(&self) -> WifirstR {
        WifirstR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 21 - < DMA reset"]
    #[inline(always)]
    pub fn dmarst(&self) -> DmarstR {
        DmarstR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 31 - < Blue tooth reset"]
    #[inline(always)]
    pub fn blerst(&self) -> BlerstR {
        BlerstR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < GPIO port A reset"]
    #[inline(always)]
    pub fn parst(&mut self) -> ParstW<'_, Ahb1rstSpec> {
        ParstW::new(self, 0)
    }
    #[doc = "Bit 1 - < GPIO port B reset"]
    #[inline(always)]
    pub fn pbrst(&mut self) -> PbrstW<'_, Ahb1rstSpec> {
        PbrstW::new(self, 1)
    }
    #[doc = "Bit 2 - < GPIO port C reset"]
    #[inline(always)]
    pub fn pcrst(&mut self) -> PcrstW<'_, Ahb1rstSpec> {
        PcrstW::new(self, 2)
    }
    #[doc = "Bit 12 - < CRC reset"]
    #[inline(always)]
    pub fn crcrst(&mut self) -> CrcrstW<'_, Ahb1rstSpec> {
        CrcrstW::new(self, 12)
    }
    #[doc = "Bit 13 - < WIFI reset"]
    #[inline(always)]
    pub fn wifirst(&mut self) -> WifirstW<'_, Ahb1rstSpec> {
        WifirstW::new(self, 13)
    }
    #[doc = "Bit 21 - < DMA reset"]
    #[inline(always)]
    pub fn dmarst(&mut self) -> DmarstW<'_, Ahb1rstSpec> {
        DmarstW::new(self, 21)
    }
    #[doc = "Bit 31 - < Blue tooth reset"]
    #[inline(always)]
    pub fn blerst(&mut self) -> BlerstW<'_, Ahb1rstSpec> {
        BlerstW::new(self, 31)
    }
}
#[doc = "< AHB1 reset register\n\nYou can [`read`](crate::Reg::read) this register and get [`ahb1rst::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahb1rst::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ahb1rstSpec;
impl crate::RegisterSpec for Ahb1rstSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ahb1rst::R`](R) reader structure"]
impl crate::Readable for Ahb1rstSpec {}
#[doc = "`write(|w| ..)` method takes [`ahb1rst::W`](W) writer structure"]
impl crate::Writable for Ahb1rstSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ahb1rst to value 0"]
impl crate::Resettable for Ahb1rstSpec {}

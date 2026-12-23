#[doc = "Register `ahb1en` reader"]
pub type R = crate::R<Ahb1enSpec>;
#[doc = "Register `ahb1en` writer"]
pub type W = crate::W<Ahb1enSpec>;
#[doc = "Field `paen` reader - < GPIO port A clock enable"]
pub type PaenR = crate::BitReader;
#[doc = "Field `paen` writer - < GPIO port A clock enable"]
pub type PaenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pben` reader - < GPIO port B clock enable"]
pub type PbenR = crate::BitReader;
#[doc = "Field `pben` writer - < GPIO port B clock enable"]
pub type PbenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pcen` reader - < GPIO port C clock enable"]
pub type PcenR = crate::BitReader;
#[doc = "Field `pcen` writer - < GPIO port C clock enable"]
pub type PcenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `crcen` reader - < CRC clock enable"]
pub type CrcenR = crate::BitReader;
#[doc = "Field `crcen` writer - < CRC clock enable"]
pub type CrcenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wifien` reader - < WIFI module clock enable"]
pub type WifienR = crate::BitReader;
#[doc = "Field `wifien` writer - < WIFI module clock enable"]
pub type WifienW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wifirunen` reader - < WIFIRUNEN clock enable"]
pub type WifirunenR = crate::BitReader;
#[doc = "Field `wifirunen` writer - < WIFIRUNEN clock enable"]
pub type WifirunenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sram0en` reader - < SRAM0 clock enable"]
pub type Sram0enR = crate::BitReader;
#[doc = "Field `sram0en` writer - < SRAM0 clock enable"]
pub type Sram0enW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sram1en` reader - < SRAM1 clock enable"]
pub type Sram1enR = crate::BitReader;
#[doc = "Field `sram1en` writer - < SRAM1 clock enable"]
pub type Sram1enW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sram2en` reader - < SRAM2 clock enable"]
pub type Sram2enR = crate::BitReader;
#[doc = "Field `sram2en` writer - < SRAM2 clock enable"]
pub type Sram2enW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sram3en` reader - < SRAM3 clock enable"]
pub type Sram3enR = crate::BitReader;
#[doc = "Field `sram3en` writer - < SRAM3 clock enable"]
pub type Sram3enW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dmaen` reader - < DMA clock enable"]
pub type DmaenR = crate::BitReader;
#[doc = "Field `dmaen` writer - < DMA clock enable"]
pub type DmaenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `bleen` reader - < Blue tooth clock enable"]
pub type BleenR = crate::BitReader;
#[doc = "Field `bleen` writer - < Blue tooth clock enable"]
pub type BleenW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < GPIO port A clock enable"]
    #[inline(always)]
    pub fn paen(&self) -> PaenR {
        PaenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < GPIO port B clock enable"]
    #[inline(always)]
    pub fn pben(&self) -> PbenR {
        PbenR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < GPIO port C clock enable"]
    #[inline(always)]
    pub fn pcen(&self) -> PcenR {
        PcenR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 12 - < CRC clock enable"]
    #[inline(always)]
    pub fn crcen(&self) -> CrcenR {
        CrcenR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - < WIFI module clock enable"]
    #[inline(always)]
    pub fn wifien(&self) -> WifienR {
        WifienR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - < WIFIRUNEN clock enable"]
    #[inline(always)]
    pub fn wifirunen(&self) -> WifirunenR {
        WifirunenR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 16 - < SRAM0 clock enable"]
    #[inline(always)]
    pub fn sram0en(&self) -> Sram0enR {
        Sram0enR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - < SRAM1 clock enable"]
    #[inline(always)]
    pub fn sram1en(&self) -> Sram1enR {
        Sram1enR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - < SRAM2 clock enable"]
    #[inline(always)]
    pub fn sram2en(&self) -> Sram2enR {
        Sram2enR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - < SRAM3 clock enable"]
    #[inline(always)]
    pub fn sram3en(&self) -> Sram3enR {
        Sram3enR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 21 - < DMA clock enable"]
    #[inline(always)]
    pub fn dmaen(&self) -> DmaenR {
        DmaenR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 31 - < Blue tooth clock enable"]
    #[inline(always)]
    pub fn bleen(&self) -> BleenR {
        BleenR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < GPIO port A clock enable"]
    #[inline(always)]
    pub fn paen(&mut self) -> PaenW<'_, Ahb1enSpec> {
        PaenW::new(self, 0)
    }
    #[doc = "Bit 1 - < GPIO port B clock enable"]
    #[inline(always)]
    pub fn pben(&mut self) -> PbenW<'_, Ahb1enSpec> {
        PbenW::new(self, 1)
    }
    #[doc = "Bit 2 - < GPIO port C clock enable"]
    #[inline(always)]
    pub fn pcen(&mut self) -> PcenW<'_, Ahb1enSpec> {
        PcenW::new(self, 2)
    }
    #[doc = "Bit 12 - < CRC clock enable"]
    #[inline(always)]
    pub fn crcen(&mut self) -> CrcenW<'_, Ahb1enSpec> {
        CrcenW::new(self, 12)
    }
    #[doc = "Bit 13 - < WIFI module clock enable"]
    #[inline(always)]
    pub fn wifien(&mut self) -> WifienW<'_, Ahb1enSpec> {
        WifienW::new(self, 13)
    }
    #[doc = "Bit 14 - < WIFIRUNEN clock enable"]
    #[inline(always)]
    pub fn wifirunen(&mut self) -> WifirunenW<'_, Ahb1enSpec> {
        WifirunenW::new(self, 14)
    }
    #[doc = "Bit 16 - < SRAM0 clock enable"]
    #[inline(always)]
    pub fn sram0en(&mut self) -> Sram0enW<'_, Ahb1enSpec> {
        Sram0enW::new(self, 16)
    }
    #[doc = "Bit 17 - < SRAM1 clock enable"]
    #[inline(always)]
    pub fn sram1en(&mut self) -> Sram1enW<'_, Ahb1enSpec> {
        Sram1enW::new(self, 17)
    }
    #[doc = "Bit 18 - < SRAM2 clock enable"]
    #[inline(always)]
    pub fn sram2en(&mut self) -> Sram2enW<'_, Ahb1enSpec> {
        Sram2enW::new(self, 18)
    }
    #[doc = "Bit 19 - < SRAM3 clock enable"]
    #[inline(always)]
    pub fn sram3en(&mut self) -> Sram3enW<'_, Ahb1enSpec> {
        Sram3enW::new(self, 19)
    }
    #[doc = "Bit 21 - < DMA clock enable"]
    #[inline(always)]
    pub fn dmaen(&mut self) -> DmaenW<'_, Ahb1enSpec> {
        DmaenW::new(self, 21)
    }
    #[doc = "Bit 31 - < Blue tooth clock enable"]
    #[inline(always)]
    pub fn bleen(&mut self) -> BleenW<'_, Ahb1enSpec> {
        BleenW::new(self, 31)
    }
}
#[doc = "< AHB1 enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`ahb1en::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahb1en::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ahb1enSpec;
impl crate::RegisterSpec for Ahb1enSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ahb1en::R`](R) reader structure"]
impl crate::Readable for Ahb1enSpec {}
#[doc = "`write(|w| ..)` method takes [`ahb1en::W`](W) writer structure"]
impl crate::Writable for Ahb1enSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ahb1en to value 0"]
impl crate::Resettable for Ahb1enSpec {}

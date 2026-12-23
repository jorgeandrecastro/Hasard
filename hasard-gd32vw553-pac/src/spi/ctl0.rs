#[doc = "Register `ctl0` reader"]
pub type R = crate::R<Ctl0Spec>;
#[doc = "Register `ctl0` writer"]
pub type W = crate::W<Ctl0Spec>;
#[doc = "Field `ckph` reader - < clock phase selection"]
pub type CkphR = crate::BitReader;
#[doc = "Field `ckph` writer - < clock phase selection"]
pub type CkphW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ckpl` reader - < clock polarity selection"]
pub type CkplR = crate::BitReader;
#[doc = "Field `ckpl` writer - < clock polarity selection"]
pub type CkplW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mstmod` reader - < master mode enable"]
pub type MstmodR = crate::BitReader;
#[doc = "Field `mstmod` writer - < master mode enable"]
pub type MstmodW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `psc` reader - < master clock prescaler selection"]
pub type PscR = crate::FieldReader;
#[doc = "Field `psc` writer - < master clock prescaler selection"]
pub type PscW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `spien` reader - < SPI enable"]
pub type SpienR = crate::BitReader;
#[doc = "Field `spien` writer - < SPI enable"]
pub type SpienW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lf` reader - < LSB first mode"]
pub type LfR = crate::BitReader;
#[doc = "Field `lf` writer - < LSB first mode"]
pub type LfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `swnss` reader - < NSS pin selection in NSS software mode"]
pub type SwnssR = crate::BitReader;
#[doc = "Field `swnss` writer - < NSS pin selection in NSS software mode"]
pub type SwnssW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `swnssen` reader - < NSS software mode selection"]
pub type SwnssenR = crate::BitReader;
#[doc = "Field `swnssen` writer - < NSS software mode selection"]
pub type SwnssenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ro` reader - < receive only"]
pub type RoR = crate::BitReader;
#[doc = "Field `ro` writer - < receive only"]
pub type RoW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ff16` reader - < data frame size"]
pub type Ff16R = crate::BitReader;
#[doc = "Field `ff16` writer - < data frame size"]
pub type Ff16W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `crcnt` reader - < CRC next transfer"]
pub type CrcntR = crate::BitReader;
#[doc = "Field `crcnt` writer - < CRC next transfer"]
pub type CrcntW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `crcen` reader - < CRC calculation enable"]
pub type CrcenR = crate::BitReader;
#[doc = "Field `crcen` writer - < CRC calculation enable"]
pub type CrcenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `bdoen` reader - < bidirectional transmit output enable"]
pub type BdoenR = crate::BitReader;
#[doc = "Field `bdoen` writer - < bidirectional transmit output enable"]
pub type BdoenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `bden` reader - < bidirectional enable"]
pub type BdenR = crate::BitReader;
#[doc = "Field `bden` writer - < bidirectional enable"]
pub type BdenW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < clock phase selection"]
    #[inline(always)]
    pub fn ckph(&self) -> CkphR {
        CkphR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < clock polarity selection"]
    #[inline(always)]
    pub fn ckpl(&self) -> CkplR {
        CkplR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < master mode enable"]
    #[inline(always)]
    pub fn mstmod(&self) -> MstmodR {
        MstmodR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:5 - < master clock prescaler selection"]
    #[inline(always)]
    pub fn psc(&self) -> PscR {
        PscR::new(((self.bits >> 3) & 7) as u8)
    }
    #[doc = "Bit 6 - < SPI enable"]
    #[inline(always)]
    pub fn spien(&self) -> SpienR {
        SpienR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - < LSB first mode"]
    #[inline(always)]
    pub fn lf(&self) -> LfR {
        LfR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - < NSS pin selection in NSS software mode"]
    #[inline(always)]
    pub fn swnss(&self) -> SwnssR {
        SwnssR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - < NSS software mode selection"]
    #[inline(always)]
    pub fn swnssen(&self) -> SwnssenR {
        SwnssenR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - < receive only"]
    #[inline(always)]
    pub fn ro(&self) -> RoR {
        RoR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - < data frame size"]
    #[inline(always)]
    pub fn ff16(&self) -> Ff16R {
        Ff16R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - < CRC next transfer"]
    #[inline(always)]
    pub fn crcnt(&self) -> CrcntR {
        CrcntR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - < CRC calculation enable"]
    #[inline(always)]
    pub fn crcen(&self) -> CrcenR {
        CrcenR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - < bidirectional transmit output enable"]
    #[inline(always)]
    pub fn bdoen(&self) -> BdoenR {
        BdoenR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - < bidirectional enable"]
    #[inline(always)]
    pub fn bden(&self) -> BdenR {
        BdenR::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < clock phase selection"]
    #[inline(always)]
    pub fn ckph(&mut self) -> CkphW<'_, Ctl0Spec> {
        CkphW::new(self, 0)
    }
    #[doc = "Bit 1 - < clock polarity selection"]
    #[inline(always)]
    pub fn ckpl(&mut self) -> CkplW<'_, Ctl0Spec> {
        CkplW::new(self, 1)
    }
    #[doc = "Bit 2 - < master mode enable"]
    #[inline(always)]
    pub fn mstmod(&mut self) -> MstmodW<'_, Ctl0Spec> {
        MstmodW::new(self, 2)
    }
    #[doc = "Bits 3:5 - < master clock prescaler selection"]
    #[inline(always)]
    pub fn psc(&mut self) -> PscW<'_, Ctl0Spec> {
        PscW::new(self, 3)
    }
    #[doc = "Bit 6 - < SPI enable"]
    #[inline(always)]
    pub fn spien(&mut self) -> SpienW<'_, Ctl0Spec> {
        SpienW::new(self, 6)
    }
    #[doc = "Bit 7 - < LSB first mode"]
    #[inline(always)]
    pub fn lf(&mut self) -> LfW<'_, Ctl0Spec> {
        LfW::new(self, 7)
    }
    #[doc = "Bit 8 - < NSS pin selection in NSS software mode"]
    #[inline(always)]
    pub fn swnss(&mut self) -> SwnssW<'_, Ctl0Spec> {
        SwnssW::new(self, 8)
    }
    #[doc = "Bit 9 - < NSS software mode selection"]
    #[inline(always)]
    pub fn swnssen(&mut self) -> SwnssenW<'_, Ctl0Spec> {
        SwnssenW::new(self, 9)
    }
    #[doc = "Bit 10 - < receive only"]
    #[inline(always)]
    pub fn ro(&mut self) -> RoW<'_, Ctl0Spec> {
        RoW::new(self, 10)
    }
    #[doc = "Bit 11 - < data frame size"]
    #[inline(always)]
    pub fn ff16(&mut self) -> Ff16W<'_, Ctl0Spec> {
        Ff16W::new(self, 11)
    }
    #[doc = "Bit 12 - < CRC next transfer"]
    #[inline(always)]
    pub fn crcnt(&mut self) -> CrcntW<'_, Ctl0Spec> {
        CrcntW::new(self, 12)
    }
    #[doc = "Bit 13 - < CRC calculation enable"]
    #[inline(always)]
    pub fn crcen(&mut self) -> CrcenW<'_, Ctl0Spec> {
        CrcenW::new(self, 13)
    }
    #[doc = "Bit 14 - < bidirectional transmit output enable"]
    #[inline(always)]
    pub fn bdoen(&mut self) -> BdoenW<'_, Ctl0Spec> {
        BdoenW::new(self, 14)
    }
    #[doc = "Bit 15 - < bidirectional enable"]
    #[inline(always)]
    pub fn bden(&mut self) -> BdenW<'_, Ctl0Spec> {
        BdenW::new(self, 15)
    }
}
#[doc = "< SPI control register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctl0Spec;
impl crate::RegisterSpec for Ctl0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctl0::R`](R) reader structure"]
impl crate::Readable for Ctl0Spec {}
#[doc = "`write(|w| ..)` method takes [`ctl0::W`](W) writer structure"]
impl crate::Writable for Ctl0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctl0 to value 0"]
impl crate::Resettable for Ctl0Spec {}

#[doc = "Register `stat` reader"]
pub type R = crate::R<StatSpec>;
#[doc = "Register `stat` writer"]
pub type W = crate::W<StatSpec>;
#[doc = "Field `rbne` reader - < receive buffer not empty"]
pub type RbneR = crate::BitReader;
#[doc = "Field `rbne` writer - < receive buffer not empty"]
pub type RbneW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tbe` reader - < transmit buffer empty"]
pub type TbeR = crate::BitReader;
#[doc = "Field `tbe` writer - < transmit buffer empty"]
pub type TbeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `crcerr` reader - < SPI CRC error bit"]
pub type CrcerrR = crate::BitReader;
#[doc = "Field `crcerr` writer - < SPI CRC error bit"]
pub type CrcerrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `conferr` reader - < SPI configuration error bit"]
pub type ConferrR = crate::BitReader;
#[doc = "Field `conferr` writer - < SPI configuration error bit"]
pub type ConferrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rxorerr` reader - < SPI reception overrun error bit"]
pub type RxorerrR = crate::BitReader;
#[doc = "Field `rxorerr` writer - < SPI reception overrun error bit"]
pub type RxorerrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `trans` reader - < transmitting on-going bit"]
pub type TransR = crate::BitReader;
#[doc = "Field `trans` writer - < transmitting on-going bit"]
pub type TransW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ferr` reader - < format error bit"]
pub type FerrR = crate::BitReader;
#[doc = "Field `ferr` writer - < format error bit"]
pub type FerrW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < receive buffer not empty"]
    #[inline(always)]
    pub fn rbne(&self) -> RbneR {
        RbneR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < transmit buffer empty"]
    #[inline(always)]
    pub fn tbe(&self) -> TbeR {
        TbeR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 4 - < SPI CRC error bit"]
    #[inline(always)]
    pub fn crcerr(&self) -> CrcerrR {
        CrcerrR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - < SPI configuration error bit"]
    #[inline(always)]
    pub fn conferr(&self) -> ConferrR {
        ConferrR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - < SPI reception overrun error bit"]
    #[inline(always)]
    pub fn rxorerr(&self) -> RxorerrR {
        RxorerrR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - < transmitting on-going bit"]
    #[inline(always)]
    pub fn trans(&self) -> TransR {
        TransR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - < format error bit"]
    #[inline(always)]
    pub fn ferr(&self) -> FerrR {
        FerrR::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < receive buffer not empty"]
    #[inline(always)]
    pub fn rbne(&mut self) -> RbneW<'_, StatSpec> {
        RbneW::new(self, 0)
    }
    #[doc = "Bit 1 - < transmit buffer empty"]
    #[inline(always)]
    pub fn tbe(&mut self) -> TbeW<'_, StatSpec> {
        TbeW::new(self, 1)
    }
    #[doc = "Bit 4 - < SPI CRC error bit"]
    #[inline(always)]
    pub fn crcerr(&mut self) -> CrcerrW<'_, StatSpec> {
        CrcerrW::new(self, 4)
    }
    #[doc = "Bit 5 - < SPI configuration error bit"]
    #[inline(always)]
    pub fn conferr(&mut self) -> ConferrW<'_, StatSpec> {
        ConferrW::new(self, 5)
    }
    #[doc = "Bit 6 - < SPI reception overrun error bit"]
    #[inline(always)]
    pub fn rxorerr(&mut self) -> RxorerrW<'_, StatSpec> {
        RxorerrW::new(self, 6)
    }
    #[doc = "Bit 7 - < transmitting on-going bit"]
    #[inline(always)]
    pub fn trans(&mut self) -> TransW<'_, StatSpec> {
        TransW::new(self, 7)
    }
    #[doc = "Bit 8 - < format error bit"]
    #[inline(always)]
    pub fn ferr(&mut self) -> FerrW<'_, StatSpec> {
        FerrW::new(self, 8)
    }
}
#[doc = "< SPI status register\n\nYou can [`read`](crate::Reg::read) this register and get [`stat::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`stat::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct StatSpec;
impl crate::RegisterSpec for StatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`stat::R`](R) reader structure"]
impl crate::Readable for StatSpec {}
#[doc = "`write(|w| ..)` method takes [`stat::W`](W) writer structure"]
impl crate::Writable for StatSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets stat to value 0"]
impl crate::Resettable for StatSpec {}

#[doc = "Register `stat` reader"]
pub type R = crate::R<StatSpec>;
#[doc = "Register `stat` writer"]
pub type W = crate::W<StatSpec>;
#[doc = "Field `tbe` reader - < I2C_TDATA is empty during transmitting"]
pub type TbeR = crate::BitReader;
#[doc = "Field `tbe` writer - < I2C_TDATA is empty during transmitting"]
pub type TbeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ti` reader - < transmit interrupt"]
pub type TiR = crate::BitReader;
#[doc = "Field `ti` writer - < transmit interrupt"]
pub type TiW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rbne` reader - < I2C_RDATA is not empty during receiving"]
pub type RbneR = crate::BitReader;
#[doc = "Field `rbne` writer - < I2C_RDATA is not empty during receiving"]
pub type RbneW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `addsend` reader - < address received matches in slave mode"]
pub type AddsendR = crate::BitReader;
#[doc = "Field `addsend` writer - < address received matches in slave mode"]
pub type AddsendW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `nack` reader - < not acknowledge flag"]
pub type NackR = crate::BitReader;
#[doc = "Field `nack` writer - < not acknowledge flag"]
pub type NackW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `stpdet` reader - < STOP condition detected in slave mode"]
pub type StpdetR = crate::BitReader;
#[doc = "Field `stpdet` writer - < STOP condition detected in slave mode"]
pub type StpdetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tc` reader - < transfer complete in master mode"]
pub type TcR = crate::BitReader;
#[doc = "Field `tc` writer - < transfer complete in master mode"]
pub type TcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tcr` reader - < transfer complete reload"]
pub type TcrR = crate::BitReader;
#[doc = "Field `tcr` writer - < transfer complete reload"]
pub type TcrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `berr` reader - < bus error"]
pub type BerrR = crate::BitReader;
#[doc = "Field `berr` writer - < bus error"]
pub type BerrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lostarb` reader - < arbitration lost"]
pub type LostarbR = crate::BitReader;
#[doc = "Field `lostarb` writer - < arbitration lost"]
pub type LostarbW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ouerr` reader - < overrun/underrun error in slave mode"]
pub type OuerrR = crate::BitReader;
#[doc = "Field `ouerr` writer - < overrun/underrun error in slave mode"]
pub type OuerrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pecerr` reader - < PEC error"]
pub type PecerrR = crate::BitReader;
#[doc = "Field `pecerr` writer - < PEC error"]
pub type PecerrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timeout` reader - < timeout flag"]
pub type TimeoutR = crate::BitReader;
#[doc = "Field `timeout` writer - < timeout flag"]
pub type TimeoutW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `smbalt` reader - < SMBus alert"]
pub type SmbaltR = crate::BitReader;
#[doc = "Field `smbalt` writer - < SMBus alert"]
pub type SmbaltW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2cbsy` reader - < busy flag"]
pub type I2cbsyR = crate::BitReader;
#[doc = "Field `i2cbsy` writer - < busy flag"]
pub type I2cbsyW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tr` reader - < whether the I2C is a transmitter or a receiver in slave mode"]
pub type TrR = crate::BitReader;
#[doc = "Field `tr` writer - < whether the I2C is a transmitter or a receiver in slave mode"]
pub type TrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `readdr` reader - < received match address in slave mode"]
pub type ReaddrR = crate::FieldReader;
#[doc = "Field `readdr` writer - < received match address in slave mode"]
pub type ReaddrW<'a, REG> = crate::FieldWriter<'a, REG, 7>;
impl R {
    #[doc = "Bit 0 - < I2C_TDATA is empty during transmitting"]
    #[inline(always)]
    pub fn tbe(&self) -> TbeR {
        TbeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < transmit interrupt"]
    #[inline(always)]
    pub fn ti(&self) -> TiR {
        TiR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < I2C_RDATA is not empty during receiving"]
    #[inline(always)]
    pub fn rbne(&self) -> RbneR {
        RbneR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < address received matches in slave mode"]
    #[inline(always)]
    pub fn addsend(&self) -> AddsendR {
        AddsendR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < not acknowledge flag"]
    #[inline(always)]
    pub fn nack(&self) -> NackR {
        NackR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - < STOP condition detected in slave mode"]
    #[inline(always)]
    pub fn stpdet(&self) -> StpdetR {
        StpdetR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - < transfer complete in master mode"]
    #[inline(always)]
    pub fn tc(&self) -> TcR {
        TcR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - < transfer complete reload"]
    #[inline(always)]
    pub fn tcr(&self) -> TcrR {
        TcrR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - < bus error"]
    #[inline(always)]
    pub fn berr(&self) -> BerrR {
        BerrR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - < arbitration lost"]
    #[inline(always)]
    pub fn lostarb(&self) -> LostarbR {
        LostarbR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - < overrun/underrun error in slave mode"]
    #[inline(always)]
    pub fn ouerr(&self) -> OuerrR {
        OuerrR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - < PEC error"]
    #[inline(always)]
    pub fn pecerr(&self) -> PecerrR {
        PecerrR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - < timeout flag"]
    #[inline(always)]
    pub fn timeout(&self) -> TimeoutR {
        TimeoutR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - < SMBus alert"]
    #[inline(always)]
    pub fn smbalt(&self) -> SmbaltR {
        SmbaltR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 15 - < busy flag"]
    #[inline(always)]
    pub fn i2cbsy(&self) -> I2cbsyR {
        I2cbsyR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - < whether the I2C is a transmitter or a receiver in slave mode"]
    #[inline(always)]
    pub fn tr(&self) -> TrR {
        TrR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:23 - < received match address in slave mode"]
    #[inline(always)]
    pub fn readdr(&self) -> ReaddrR {
        ReaddrR::new(((self.bits >> 17) & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - < I2C_TDATA is empty during transmitting"]
    #[inline(always)]
    pub fn tbe(&mut self) -> TbeW<'_, StatSpec> {
        TbeW::new(self, 0)
    }
    #[doc = "Bit 1 - < transmit interrupt"]
    #[inline(always)]
    pub fn ti(&mut self) -> TiW<'_, StatSpec> {
        TiW::new(self, 1)
    }
    #[doc = "Bit 2 - < I2C_RDATA is not empty during receiving"]
    #[inline(always)]
    pub fn rbne(&mut self) -> RbneW<'_, StatSpec> {
        RbneW::new(self, 2)
    }
    #[doc = "Bit 3 - < address received matches in slave mode"]
    #[inline(always)]
    pub fn addsend(&mut self) -> AddsendW<'_, StatSpec> {
        AddsendW::new(self, 3)
    }
    #[doc = "Bit 4 - < not acknowledge flag"]
    #[inline(always)]
    pub fn nack(&mut self) -> NackW<'_, StatSpec> {
        NackW::new(self, 4)
    }
    #[doc = "Bit 5 - < STOP condition detected in slave mode"]
    #[inline(always)]
    pub fn stpdet(&mut self) -> StpdetW<'_, StatSpec> {
        StpdetW::new(self, 5)
    }
    #[doc = "Bit 6 - < transfer complete in master mode"]
    #[inline(always)]
    pub fn tc(&mut self) -> TcW<'_, StatSpec> {
        TcW::new(self, 6)
    }
    #[doc = "Bit 7 - < transfer complete reload"]
    #[inline(always)]
    pub fn tcr(&mut self) -> TcrW<'_, StatSpec> {
        TcrW::new(self, 7)
    }
    #[doc = "Bit 8 - < bus error"]
    #[inline(always)]
    pub fn berr(&mut self) -> BerrW<'_, StatSpec> {
        BerrW::new(self, 8)
    }
    #[doc = "Bit 9 - < arbitration lost"]
    #[inline(always)]
    pub fn lostarb(&mut self) -> LostarbW<'_, StatSpec> {
        LostarbW::new(self, 9)
    }
    #[doc = "Bit 10 - < overrun/underrun error in slave mode"]
    #[inline(always)]
    pub fn ouerr(&mut self) -> OuerrW<'_, StatSpec> {
        OuerrW::new(self, 10)
    }
    #[doc = "Bit 11 - < PEC error"]
    #[inline(always)]
    pub fn pecerr(&mut self) -> PecerrW<'_, StatSpec> {
        PecerrW::new(self, 11)
    }
    #[doc = "Bit 12 - < timeout flag"]
    #[inline(always)]
    pub fn timeout(&mut self) -> TimeoutW<'_, StatSpec> {
        TimeoutW::new(self, 12)
    }
    #[doc = "Bit 13 - < SMBus alert"]
    #[inline(always)]
    pub fn smbalt(&mut self) -> SmbaltW<'_, StatSpec> {
        SmbaltW::new(self, 13)
    }
    #[doc = "Bit 15 - < busy flag"]
    #[inline(always)]
    pub fn i2cbsy(&mut self) -> I2cbsyW<'_, StatSpec> {
        I2cbsyW::new(self, 15)
    }
    #[doc = "Bit 16 - < whether the I2C is a transmitter or a receiver in slave mode"]
    #[inline(always)]
    pub fn tr(&mut self) -> TrW<'_, StatSpec> {
        TrW::new(self, 16)
    }
    #[doc = "Bits 17:23 - < received match address in slave mode"]
    #[inline(always)]
    pub fn readdr(&mut self) -> ReaddrW<'_, StatSpec> {
        ReaddrW::new(self, 17)
    }
}
#[doc = "< I2C status register\n\nYou can [`read`](crate::Reg::read) this register and get [`stat::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`stat::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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

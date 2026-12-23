#[doc = "Register `ctl1` reader"]
pub type R = crate::R<Ctl1Spec>;
#[doc = "Register `ctl1` writer"]
pub type W = crate::W<Ctl1Spec>;
#[doc = "Field `saddress` reader - < slave address to be sent"]
pub type SaddressR = crate::FieldReader<u16>;
#[doc = "Field `saddress` writer - < slave address to be sent"]
pub type SaddressW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `trdir` reader - < transfer direction in master mode"]
pub type TrdirR = crate::BitReader;
#[doc = "Field `trdir` writer - < transfer direction in master mode"]
pub type TrdirW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `add10en` reader - < 10-bit addressing mode enable in master mode"]
pub type Add10enR = crate::BitReader;
#[doc = "Field `add10en` writer - < 10-bit addressing mode enable in master mode"]
pub type Add10enW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `head10r` reader - < 10-bit address header executes read direction only in master receive mode"]
pub type Head10rR = crate::BitReader;
#[doc = "Field `head10r` writer - < 10-bit address header executes read direction only in master receive mode"]
pub type Head10rW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `start` reader - < generate a START condition on I2C bus"]
pub type StartR = crate::BitReader;
#[doc = "Field `start` writer - < generate a START condition on I2C bus"]
pub type StartW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `stop` reader - < generate a STOP condition on I2C bus"]
pub type StopR = crate::BitReader;
#[doc = "Field `stop` writer - < generate a STOP condition on I2C bus"]
pub type StopW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `nacken` reader - < generate NACK in slave mode"]
pub type NackenR = crate::BitReader;
#[doc = "Field `nacken` writer - < generate NACK in slave mode"]
pub type NackenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `bytenum` reader - < number of bytes to be transferred"]
pub type BytenumR = crate::FieldReader;
#[doc = "Field `bytenum` writer - < number of bytes to be transferred"]
pub type BytenumW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `reload` reader - < reload mode enable"]
pub type ReloadR = crate::BitReader;
#[doc = "Field `reload` writer - < reload mode enable"]
pub type ReloadW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `autoend` reader - < automatic end mode in master mode"]
pub type AutoendR = crate::BitReader;
#[doc = "Field `autoend` writer - < automatic end mode in master mode"]
pub type AutoendW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pectrans` reader - < PEC transfer"]
pub type PectransR = crate::BitReader;
#[doc = "Field `pectrans` writer - < PEC transfer"]
pub type PectransW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:9 - < slave address to be sent"]
    #[inline(always)]
    pub fn saddress(&self) -> SaddressR {
        SaddressR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bit 10 - < transfer direction in master mode"]
    #[inline(always)]
    pub fn trdir(&self) -> TrdirR {
        TrdirR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - < 10-bit addressing mode enable in master mode"]
    #[inline(always)]
    pub fn add10en(&self) -> Add10enR {
        Add10enR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - < 10-bit address header executes read direction only in master receive mode"]
    #[inline(always)]
    pub fn head10r(&self) -> Head10rR {
        Head10rR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - < generate a START condition on I2C bus"]
    #[inline(always)]
    pub fn start(&self) -> StartR {
        StartR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - < generate a STOP condition on I2C bus"]
    #[inline(always)]
    pub fn stop(&self) -> StopR {
        StopR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - < generate NACK in slave mode"]
    #[inline(always)]
    pub fn nacken(&self) -> NackenR {
        NackenR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:23 - < number of bytes to be transferred"]
    #[inline(always)]
    pub fn bytenum(&self) -> BytenumR {
        BytenumR::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bit 24 - < reload mode enable"]
    #[inline(always)]
    pub fn reload(&self) -> ReloadR {
        ReloadR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - < automatic end mode in master mode"]
    #[inline(always)]
    pub fn autoend(&self) -> AutoendR {
        AutoendR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - < PEC transfer"]
    #[inline(always)]
    pub fn pectrans(&self) -> PectransR {
        PectransR::new(((self.bits >> 26) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:9 - < slave address to be sent"]
    #[inline(always)]
    pub fn saddress(&mut self) -> SaddressW<'_, Ctl1Spec> {
        SaddressW::new(self, 0)
    }
    #[doc = "Bit 10 - < transfer direction in master mode"]
    #[inline(always)]
    pub fn trdir(&mut self) -> TrdirW<'_, Ctl1Spec> {
        TrdirW::new(self, 10)
    }
    #[doc = "Bit 11 - < 10-bit addressing mode enable in master mode"]
    #[inline(always)]
    pub fn add10en(&mut self) -> Add10enW<'_, Ctl1Spec> {
        Add10enW::new(self, 11)
    }
    #[doc = "Bit 12 - < 10-bit address header executes read direction only in master receive mode"]
    #[inline(always)]
    pub fn head10r(&mut self) -> Head10rW<'_, Ctl1Spec> {
        Head10rW::new(self, 12)
    }
    #[doc = "Bit 13 - < generate a START condition on I2C bus"]
    #[inline(always)]
    pub fn start(&mut self) -> StartW<'_, Ctl1Spec> {
        StartW::new(self, 13)
    }
    #[doc = "Bit 14 - < generate a STOP condition on I2C bus"]
    #[inline(always)]
    pub fn stop(&mut self) -> StopW<'_, Ctl1Spec> {
        StopW::new(self, 14)
    }
    #[doc = "Bit 15 - < generate NACK in slave mode"]
    #[inline(always)]
    pub fn nacken(&mut self) -> NackenW<'_, Ctl1Spec> {
        NackenW::new(self, 15)
    }
    #[doc = "Bits 16:23 - < number of bytes to be transferred"]
    #[inline(always)]
    pub fn bytenum(&mut self) -> BytenumW<'_, Ctl1Spec> {
        BytenumW::new(self, 16)
    }
    #[doc = "Bit 24 - < reload mode enable"]
    #[inline(always)]
    pub fn reload(&mut self) -> ReloadW<'_, Ctl1Spec> {
        ReloadW::new(self, 24)
    }
    #[doc = "Bit 25 - < automatic end mode in master mode"]
    #[inline(always)]
    pub fn autoend(&mut self) -> AutoendW<'_, Ctl1Spec> {
        AutoendW::new(self, 25)
    }
    #[doc = "Bit 26 - < PEC transfer"]
    #[inline(always)]
    pub fn pectrans(&mut self) -> PectransW<'_, Ctl1Spec> {
        PectransW::new(self, 26)
    }
}
#[doc = "< I2C control register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctl1Spec;
impl crate::RegisterSpec for Ctl1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctl1::R`](R) reader structure"]
impl crate::Readable for Ctl1Spec {}
#[doc = "`write(|w| ..)` method takes [`ctl1::W`](W) writer structure"]
impl crate::Writable for Ctl1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctl1 to value 0"]
impl crate::Resettable for Ctl1Spec {}

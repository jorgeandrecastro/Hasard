#[doc = "Register `sub_address` reader"]
pub type R = crate::R<SubAddressSpec>;
#[doc = "Register `sub_address` writer"]
pub type W = crate::W<SubAddressSpec>;
#[doc = "Field `byte(0-3)` reader - I2C sub-address byte %s"]
pub type ByteR = crate::FieldReader;
#[doc = "Field `byte(0-3)` writer - I2C sub-address byte %s"]
pub type ByteW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `i2c_cr_i2c_sub_addr_b1` reader - "]
pub type I2cCrI2cSubAddrB1R = crate::FieldReader;
#[doc = "Field `i2c_cr_i2c_sub_addr_b1` writer - "]
pub type I2cCrI2cSubAddrB1W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `i2c_cr_i2c_sub_addr_b2` reader - "]
pub type I2cCrI2cSubAddrB2R = crate::FieldReader;
#[doc = "Field `i2c_cr_i2c_sub_addr_b2` writer - "]
pub type I2cCrI2cSubAddrB2W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `i2c_cr_i2c_sub_addr_b3` reader - "]
pub type I2cCrI2cSubAddrB3R = crate::FieldReader;
#[doc = "Field `i2c_cr_i2c_sub_addr_b3` writer - "]
pub type I2cCrI2cSubAddrB3W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "I2C sub-address byte (0-3)"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `byte0` field.</div>"]
    #[inline(always)]
    pub fn byte(&self, n: u8) -> ByteR {
        #[allow(clippy::no_effect)]
        [(); 4][n as usize];
        ByteR::new(((self.bits >> (n * 8)) & 0xff) as u8)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "I2C sub-address byte (0-3)"]
    #[inline(always)]
    pub fn byte_iter(&self) -> impl Iterator<Item = ByteR> + '_ {
        (0..4).map(move |n| ByteR::new(((self.bits >> (n * 8)) & 0xff) as u8))
    }
    #[doc = "Bits 0:7 - I2C sub-address byte 0"]
    #[inline(always)]
    pub fn byte0(&self) -> ByteR {
        ByteR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - I2C sub-address byte 1"]
    #[inline(always)]
    pub fn byte1(&self) -> ByteR {
        ByteR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - I2C sub-address byte 2"]
    #[inline(always)]
    pub fn byte2(&self) -> ByteR {
        ByteR::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - I2C sub-address byte 3"]
    #[inline(always)]
    pub fn byte3(&self) -> ByteR {
        ByteR::new(((self.bits >> 24) & 0xff) as u8)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn i2c_cr_i2c_sub_addr_b1(&self) -> I2cCrI2cSubAddrB1R {
        I2cCrI2cSubAddrB1R::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn i2c_cr_i2c_sub_addr_b2(&self) -> I2cCrI2cSubAddrB2R {
        I2cCrI2cSubAddrB2R::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31"]
    #[inline(always)]
    pub fn i2c_cr_i2c_sub_addr_b3(&self) -> I2cCrI2cSubAddrB3R {
        I2cCrI2cSubAddrB3R::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "I2C sub-address byte (0-3)"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `byte0` field.</div>"]
    #[inline(always)]
    pub fn byte(&mut self, n: u8) -> ByteW<'_, SubAddressSpec> {
        #[allow(clippy::no_effect)]
        [(); 4][n as usize];
        ByteW::new(self, n * 8)
    }
    #[doc = "Bits 0:7 - I2C sub-address byte 0"]
    #[inline(always)]
    pub fn byte0(&mut self) -> ByteW<'_, SubAddressSpec> {
        ByteW::new(self, 0)
    }
    #[doc = "Bits 8:15 - I2C sub-address byte 1"]
    #[inline(always)]
    pub fn byte1(&mut self) -> ByteW<'_, SubAddressSpec> {
        ByteW::new(self, 8)
    }
    #[doc = "Bits 16:23 - I2C sub-address byte 2"]
    #[inline(always)]
    pub fn byte2(&mut self) -> ByteW<'_, SubAddressSpec> {
        ByteW::new(self, 16)
    }
    #[doc = "Bits 24:31 - I2C sub-address byte 3"]
    #[inline(always)]
    pub fn byte3(&mut self) -> ByteW<'_, SubAddressSpec> {
        ByteW::new(self, 24)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn i2c_cr_i2c_sub_addr_b1(&mut self) -> I2cCrI2cSubAddrB1W<'_, SubAddressSpec> {
        I2cCrI2cSubAddrB1W::new(self, 8)
    }
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn i2c_cr_i2c_sub_addr_b2(&mut self) -> I2cCrI2cSubAddrB2W<'_, SubAddressSpec> {
        I2cCrI2cSubAddrB2W::new(self, 16)
    }
    #[doc = "Bits 24:31"]
    #[inline(always)]
    pub fn i2c_cr_i2c_sub_addr_b3(&mut self) -> I2cCrI2cSubAddrB3W<'_, SubAddressSpec> {
        I2cCrI2cSubAddrB3W::new(self, 24)
    }
}
#[doc = "Register address of slave device\n\nYou can [`read`](crate::Reg::read) this register and get [`sub_address::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sub_address::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SubAddressSpec;
impl crate::RegisterSpec for SubAddressSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sub_address::R`](R) reader structure"]
impl crate::Readable for SubAddressSpec {}
#[doc = "`write(|w| ..)` method takes [`sub_address::W`](W) writer structure"]
impl crate::Writable for SubAddressSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets sub_address to value 0"]
impl crate::Resettable for SubAddressSpec {}

#[doc = "Register `saddr0` reader"]
pub type R = crate::R<Saddr0Spec>;
#[doc = "Register `saddr0` writer"]
pub type W = crate::W<Saddr0Spec>;
#[doc = "Field `address0` reader - < bit 0 of a 10-bit address"]
pub type Address0R = crate::BitReader;
#[doc = "Field `address0` writer - < bit 0 of a 10-bit address"]
pub type Address0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `address` reader - < 7-bit address or bits 7:1 of a 10-bit address"]
pub type AddressR = crate::FieldReader;
#[doc = "Field `address` writer - < 7-bit address or bits 7:1 of a 10-bit address"]
pub type AddressW<'a, REG> = crate::FieldWriter<'a, REG, 7>;
#[doc = "Field `address_h` reader - < highest two bits of a 10-bit address"]
pub type AddressHR = crate::FieldReader;
#[doc = "Field `address_h` writer - < highest two bits of a 10-bit address"]
pub type AddressHW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `addformat` reader - < address mode for the I2C slave"]
pub type AddformatR = crate::BitReader;
#[doc = "Field `addformat` writer - < address mode for the I2C slave"]
pub type AddformatW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `addressen` reader - < I2C address enable"]
pub type AddressenR = crate::BitReader;
#[doc = "Field `addressen` writer - < I2C address enable"]
pub type AddressenW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < bit 0 of a 10-bit address"]
    #[inline(always)]
    pub fn address0(&self) -> Address0R {
        Address0R::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:7 - < 7-bit address or bits 7:1 of a 10-bit address"]
    #[inline(always)]
    pub fn address(&self) -> AddressR {
        AddressR::new(((self.bits >> 1) & 0x7f) as u8)
    }
    #[doc = "Bits 8:9 - < highest two bits of a 10-bit address"]
    #[inline(always)]
    pub fn address_h(&self) -> AddressHR {
        AddressHR::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bit 10 - < address mode for the I2C slave"]
    #[inline(always)]
    pub fn addformat(&self) -> AddformatR {
        AddformatR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 15 - < I2C address enable"]
    #[inline(always)]
    pub fn addressen(&self) -> AddressenR {
        AddressenR::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < bit 0 of a 10-bit address"]
    #[inline(always)]
    pub fn address0(&mut self) -> Address0W<'_, Saddr0Spec> {
        Address0W::new(self, 0)
    }
    #[doc = "Bits 1:7 - < 7-bit address or bits 7:1 of a 10-bit address"]
    #[inline(always)]
    pub fn address(&mut self) -> AddressW<'_, Saddr0Spec> {
        AddressW::new(self, 1)
    }
    #[doc = "Bits 8:9 - < highest two bits of a 10-bit address"]
    #[inline(always)]
    pub fn address_h(&mut self) -> AddressHW<'_, Saddr0Spec> {
        AddressHW::new(self, 8)
    }
    #[doc = "Bit 10 - < address mode for the I2C slave"]
    #[inline(always)]
    pub fn addformat(&mut self) -> AddformatW<'_, Saddr0Spec> {
        AddformatW::new(self, 10)
    }
    #[doc = "Bit 15 - < I2C address enable"]
    #[inline(always)]
    pub fn addressen(&mut self) -> AddressenW<'_, Saddr0Spec> {
        AddressenW::new(self, 15)
    }
}
#[doc = "< I2C slave address register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`saddr0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`saddr0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Saddr0Spec;
impl crate::RegisterSpec for Saddr0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`saddr0::R`](R) reader structure"]
impl crate::Readable for Saddr0Spec {}
#[doc = "`write(|w| ..)` method takes [`saddr0::W`](W) writer structure"]
impl crate::Writable for Saddr0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets saddr0 to value 0"]
impl crate::Resettable for Saddr0Spec {}

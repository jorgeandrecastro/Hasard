#[doc = "Register `data_config` reader"]
pub type R = crate::R<DataConfigSpec>;
#[doc = "Register `data_config` writer"]
pub type W = crate::W<DataConfigSpec>;
#[doc = "Enable bit inverse in each data word\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BitOrder {
    #[doc = "1: Each byte is sent out MSB-first"]
    Inverse = 1,
    #[doc = "0: Each byte is sent out LSB-first"]
    NoInverse = 0,
}
impl From<BitOrder> for bool {
    #[inline(always)]
    fn from(variant: BitOrder) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `bit_order` reader - Enable bit inverse in each data word"]
pub type BitOrderR = crate::BitReader<BitOrder>;
impl BitOrderR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> BitOrder {
        match self.bits {
            true => BitOrder::Inverse,
            false => BitOrder::NoInverse,
        }
    }
    #[doc = "Each byte is sent out MSB-first"]
    #[inline(always)]
    pub fn is_inverse(&self) -> bool {
        *self == BitOrder::Inverse
    }
    #[doc = "Each byte is sent out LSB-first"]
    #[inline(always)]
    pub fn is_no_inverse(&self) -> bool {
        *self == BitOrder::NoInverse
    }
}
#[doc = "Field `bit_order` writer - Enable bit inverse in each data word"]
pub type BitOrderW<'a, REG> = crate::BitWriter<'a, REG, BitOrder>;
impl<'a, REG> BitOrderW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Each byte is sent out MSB-first"]
    #[inline(always)]
    pub fn inverse(self) -> &'a mut crate::W<REG> {
        self.variant(BitOrder::Inverse)
    }
    #[doc = "Each byte is sent out LSB-first"]
    #[inline(always)]
    pub fn no_inverse(self) -> &'a mut crate::W<REG> {
        self.variant(BitOrder::NoInverse)
    }
}
impl R {
    #[doc = "Bit 0 - Enable bit inverse in each data word"]
    #[inline(always)]
    pub fn bit_order(&self) -> BitOrderR {
        BitOrderR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Enable bit inverse in each data word"]
    #[inline(always)]
    pub fn bit_order(&mut self) -> BitOrderW<'_, DataConfigSpec> {
        BitOrderW::new(self, 0)
    }
}
#[doc = "Data configuration register\n\nYou can [`read`](crate::Reg::read) this register and get [`data_config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DataConfigSpec;
impl crate::RegisterSpec for DataConfigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`data_config::R`](R) reader structure"]
impl crate::Readable for DataConfigSpec {}
#[doc = "`write(|w| ..)` method takes [`data_config::W`](W) writer structure"]
impl crate::Writable for DataConfigSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets data_config to value 0"]
impl crate::Resettable for DataConfigSpec {}

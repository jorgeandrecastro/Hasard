#[doc = "Register `dat` reader"]
pub type R = crate::R<DatSpec>;
#[doc = "Register `dat` writer"]
pub type W = crate::W<DatSpec>;
#[doc = "Field `i2c1_dat` reader - "]
pub type I2c1DatR = crate::FieldReader;
#[doc = "Field `i2c1_dat` writer - "]
pub type I2c1DatW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn i2c1_dat(&self) -> I2c1DatR {
        I2c1DatR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn i2c1_dat(&mut self) -> I2c1DatW<'_, DatSpec> {
        I2c1DatW::new(self, 0)
    }
}
#[doc = "dat register\n\nYou can [`read`](crate::Reg::read) this register and get [`dat::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dat::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DatSpec;
impl crate::RegisterSpec for DatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dat::R`](R) reader structure"]
impl crate::Readable for DatSpec {}
#[doc = "`write(|w| ..)` method takes [`dat::W`](W) writer structure"]
impl crate::Writable for DatSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dat to value 0"]
impl crate::Resettable for DatSpec {}

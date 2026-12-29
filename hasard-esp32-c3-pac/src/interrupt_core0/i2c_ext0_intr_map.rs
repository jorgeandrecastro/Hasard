#[doc = "Register `I2C_EXT0_INTR_MAP` reader"]
pub type R = crate::R<I2cExt0IntrMapSpec>;
#[doc = "Register `I2C_EXT0_INTR_MAP` writer"]
pub type W = crate::W<I2cExt0IntrMapSpec>;
#[doc = "Field `I2C_EXT0_INTR_MAP` reader - reg_core0_i2c_ext0_intr_map"]
pub type I2cExt0IntrMapR = crate::FieldReader;
#[doc = "Field `I2C_EXT0_INTR_MAP` writer - reg_core0_i2c_ext0_intr_map"]
pub type I2cExt0IntrMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_i2c_ext0_intr_map"]
    #[inline(always)]
    pub fn i2c_ext0_intr_map(&self) -> I2cExt0IntrMapR {
        I2cExt0IntrMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_i2c_ext0_intr_map"]
    #[inline(always)]
    pub fn i2c_ext0_intr_map(&mut self) -> I2cExt0IntrMapW<'_, I2cExt0IntrMapSpec> {
        I2cExt0IntrMapW::new(self, 0)
    }
}
#[doc = "i2c intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`i2c_ext0_intr_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`i2c_ext0_intr_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct I2cExt0IntrMapSpec;
impl crate::RegisterSpec for I2cExt0IntrMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`i2c_ext0_intr_map::R`](R) reader structure"]
impl crate::Readable for I2cExt0IntrMapSpec {}
#[doc = "`write(|w| ..)` method takes [`i2c_ext0_intr_map::W`](W) writer structure"]
impl crate::Writable for I2cExt0IntrMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets I2C_EXT0_INTR_MAP to value 0"]
impl crate::Resettable for I2cExt0IntrMapSpec {}

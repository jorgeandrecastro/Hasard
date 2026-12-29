#[doc = "Register `I2C_MST_INT_MAP` reader"]
pub type R = crate::R<I2cMstIntMapSpec>;
#[doc = "Register `I2C_MST_INT_MAP` writer"]
pub type W = crate::W<I2cMstIntMapSpec>;
#[doc = "Field `I2C_MST_INT_MAP` reader - reg_core0_i2c_mst_int_map"]
pub type I2cMstIntMapR = crate::FieldReader;
#[doc = "Field `I2C_MST_INT_MAP` writer - reg_core0_i2c_mst_int_map"]
pub type I2cMstIntMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_i2c_mst_int_map"]
    #[inline(always)]
    pub fn i2c_mst_int_map(&self) -> I2cMstIntMapR {
        I2cMstIntMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_i2c_mst_int_map"]
    #[inline(always)]
    pub fn i2c_mst_int_map(&mut self) -> I2cMstIntMapW<'_, I2cMstIntMapSpec> {
        I2cMstIntMapW::new(self, 0)
    }
}
#[doc = "i2c intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`i2c_mst_int_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`i2c_mst_int_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct I2cMstIntMapSpec;
impl crate::RegisterSpec for I2cMstIntMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`i2c_mst_int_map::R`](R) reader structure"]
impl crate::Readable for I2cMstIntMapSpec {}
#[doc = "`write(|w| ..)` method takes [`i2c_mst_int_map::W`](W) writer structure"]
impl crate::Writable for I2cMstIntMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets I2C_MST_INT_MAP to value 0"]
impl crate::Resettable for I2cMstIntMapSpec {}

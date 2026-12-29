#[doc = "Register `I2S1_INT_MAP` reader"]
pub type R = crate::R<I2s1IntMapSpec>;
#[doc = "Register `I2S1_INT_MAP` writer"]
pub type W = crate::W<I2s1IntMapSpec>;
#[doc = "Field `I2S1_INT_MAP` reader - reg_core0_i2s1_int_map"]
pub type I2s1IntMapR = crate::FieldReader;
#[doc = "Field `I2S1_INT_MAP` writer - reg_core0_i2s1_int_map"]
pub type I2s1IntMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_i2s1_int_map"]
    #[inline(always)]
    pub fn i2s1_int_map(&self) -> I2s1IntMapR {
        I2s1IntMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_i2s1_int_map"]
    #[inline(always)]
    pub fn i2s1_int_map(&mut self) -> I2s1IntMapW<'_, I2s1IntMapSpec> {
        I2s1IntMapW::new(self, 0)
    }
}
#[doc = "spi2 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`i2s1_int_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`i2s1_int_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct I2s1IntMapSpec;
impl crate::RegisterSpec for I2s1IntMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`i2s1_int_map::R`](R) reader structure"]
impl crate::Readable for I2s1IntMapSpec {}
#[doc = "`write(|w| ..)` method takes [`i2s1_int_map::W`](W) writer structure"]
impl crate::Writable for I2s1IntMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets I2S1_INT_MAP to value 0"]
impl crate::Resettable for I2s1IntMapSpec {}

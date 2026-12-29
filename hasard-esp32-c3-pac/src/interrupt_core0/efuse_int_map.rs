#[doc = "Register `EFUSE_INT_MAP` reader"]
pub type R = crate::R<EfuseIntMapSpec>;
#[doc = "Register `EFUSE_INT_MAP` writer"]
pub type W = crate::W<EfuseIntMapSpec>;
#[doc = "Field `EFUSE_INT_MAP` reader - reg_core0_efuse_int_map"]
pub type EfuseIntMapR = crate::FieldReader;
#[doc = "Field `EFUSE_INT_MAP` writer - reg_core0_efuse_int_map"]
pub type EfuseIntMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_efuse_int_map"]
    #[inline(always)]
    pub fn efuse_int_map(&self) -> EfuseIntMapR {
        EfuseIntMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_efuse_int_map"]
    #[inline(always)]
    pub fn efuse_int_map(&mut self) -> EfuseIntMapW<'_, EfuseIntMapSpec> {
        EfuseIntMapW::new(self, 0)
    }
}
#[doc = "efuse intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`efuse_int_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`efuse_int_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct EfuseIntMapSpec;
impl crate::RegisterSpec for EfuseIntMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`efuse_int_map::R`](R) reader structure"]
impl crate::Readable for EfuseIntMapSpec {}
#[doc = "`write(|w| ..)` method takes [`efuse_int_map::W`](W) writer structure"]
impl crate::Writable for EfuseIntMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets EFUSE_INT_MAP to value 0"]
impl crate::Resettable for EfuseIntMapSpec {}

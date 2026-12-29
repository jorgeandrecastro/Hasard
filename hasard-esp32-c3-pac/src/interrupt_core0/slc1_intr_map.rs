#[doc = "Register `SLC1_INTR_MAP` reader"]
pub type R = crate::R<Slc1IntrMapSpec>;
#[doc = "Register `SLC1_INTR_MAP` writer"]
pub type W = crate::W<Slc1IntrMapSpec>;
#[doc = "Field `SLC1_INTR_MAP` reader - reg_core0_slc1_intr_map"]
pub type Slc1IntrMapR = crate::FieldReader;
#[doc = "Field `SLC1_INTR_MAP` writer - reg_core0_slc1_intr_map"]
pub type Slc1IntrMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_slc1_intr_map"]
    #[inline(always)]
    pub fn slc1_intr_map(&self) -> Slc1IntrMapR {
        Slc1IntrMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_slc1_intr_map"]
    #[inline(always)]
    pub fn slc1_intr_map(&mut self) -> Slc1IntrMapW<'_, Slc1IntrMapSpec> {
        Slc1IntrMapW::new(self, 0)
    }
}
#[doc = "slc1 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`slc1_intr_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`slc1_intr_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Slc1IntrMapSpec;
impl crate::RegisterSpec for Slc1IntrMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`slc1_intr_map::R`](R) reader structure"]
impl crate::Readable for Slc1IntrMapSpec {}
#[doc = "`write(|w| ..)` method takes [`slc1_intr_map::W`](W) writer structure"]
impl crate::Writable for Slc1IntrMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SLC1_INTR_MAP to value 0"]
impl crate::Resettable for Slc1IntrMapSpec {}

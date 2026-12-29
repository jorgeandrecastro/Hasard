#[doc = "Register `SLC0_INTR_MAP` reader"]
pub type R = crate::R<Slc0IntrMapSpec>;
#[doc = "Register `SLC0_INTR_MAP` writer"]
pub type W = crate::W<Slc0IntrMapSpec>;
#[doc = "Field `SLC0_INTR_MAP` reader - reg_core0_slc0_intr_map"]
pub type Slc0IntrMapR = crate::FieldReader;
#[doc = "Field `SLC0_INTR_MAP` writer - reg_core0_slc0_intr_map"]
pub type Slc0IntrMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_slc0_intr_map"]
    #[inline(always)]
    pub fn slc0_intr_map(&self) -> Slc0IntrMapR {
        Slc0IntrMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_slc0_intr_map"]
    #[inline(always)]
    pub fn slc0_intr_map(&mut self) -> Slc0IntrMapW<'_, Slc0IntrMapSpec> {
        Slc0IntrMapW::new(self, 0)
    }
}
#[doc = "slc0 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`slc0_intr_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`slc0_intr_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Slc0IntrMapSpec;
impl crate::RegisterSpec for Slc0IntrMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`slc0_intr_map::R`](R) reader structure"]
impl crate::Readable for Slc0IntrMapSpec {}
#[doc = "`write(|w| ..)` method takes [`slc0_intr_map::W`](W) writer structure"]
impl crate::Writable for Slc0IntrMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SLC0_INTR_MAP to value 0"]
impl crate::Resettable for Slc0IntrMapSpec {}

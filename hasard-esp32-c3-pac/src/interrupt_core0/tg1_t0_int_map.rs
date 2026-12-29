#[doc = "Register `TG1_T0_INT_MAP` reader"]
pub type R = crate::R<Tg1T0IntMapSpec>;
#[doc = "Register `TG1_T0_INT_MAP` writer"]
pub type W = crate::W<Tg1T0IntMapSpec>;
#[doc = "Field `TG1_T0_INT_MAP` reader - reg_core0_tg1_t0_int_map"]
pub type Tg1T0IntMapR = crate::FieldReader;
#[doc = "Field `TG1_T0_INT_MAP` writer - reg_core0_tg1_t0_int_map"]
pub type Tg1T0IntMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_tg1_t0_int_map"]
    #[inline(always)]
    pub fn tg1_t0_int_map(&self) -> Tg1T0IntMapR {
        Tg1T0IntMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_tg1_t0_int_map"]
    #[inline(always)]
    pub fn tg1_t0_int_map(&mut self) -> Tg1T0IntMapW<'_, Tg1T0IntMapSpec> {
        Tg1T0IntMapW::new(self, 0)
    }
}
#[doc = "tg1 to intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`tg1_t0_int_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tg1_t0_int_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Tg1T0IntMapSpec;
impl crate::RegisterSpec for Tg1T0IntMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tg1_t0_int_map::R`](R) reader structure"]
impl crate::Readable for Tg1T0IntMapSpec {}
#[doc = "`write(|w| ..)` method takes [`tg1_t0_int_map::W`](W) writer structure"]
impl crate::Writable for Tg1T0IntMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TG1_T0_INT_MAP to value 0"]
impl crate::Resettable for Tg1T0IntMapSpec {}

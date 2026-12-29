#[doc = "Register `TG_T0_INT_MAP` reader"]
pub type R = crate::R<TgT0IntMapSpec>;
#[doc = "Register `TG_T0_INT_MAP` writer"]
pub type W = crate::W<TgT0IntMapSpec>;
#[doc = "Field `TG_T0_INT_MAP` reader - reg_core0_tg_t0_int_map"]
pub type TgT0IntMapR = crate::FieldReader;
#[doc = "Field `TG_T0_INT_MAP` writer - reg_core0_tg_t0_int_map"]
pub type TgT0IntMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_tg_t0_int_map"]
    #[inline(always)]
    pub fn tg_t0_int_map(&self) -> TgT0IntMapR {
        TgT0IntMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_tg_t0_int_map"]
    #[inline(always)]
    pub fn tg_t0_int_map(&mut self) -> TgT0IntMapW<'_, TgT0IntMapSpec> {
        TgT0IntMapW::new(self, 0)
    }
}
#[doc = "tg to intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`tg_t0_int_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tg_t0_int_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TgT0IntMapSpec;
impl crate::RegisterSpec for TgT0IntMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tg_t0_int_map::R`](R) reader structure"]
impl crate::Readable for TgT0IntMapSpec {}
#[doc = "`write(|w| ..)` method takes [`tg_t0_int_map::W`](W) writer structure"]
impl crate::Writable for TgT0IntMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TG_T0_INT_MAP to value 0"]
impl crate::Resettable for TgT0IntMapSpec {}

#[doc = "Register `UHCI0_INTR_MAP` reader"]
pub type R = crate::R<Uhci0IntrMapSpec>;
#[doc = "Register `UHCI0_INTR_MAP` writer"]
pub type W = crate::W<Uhci0IntrMapSpec>;
#[doc = "Field `UHCI0_INTR_MAP` reader - reg_core0_uhci0_intr_map"]
pub type Uhci0IntrMapR = crate::FieldReader;
#[doc = "Field `UHCI0_INTR_MAP` writer - reg_core0_uhci0_intr_map"]
pub type Uhci0IntrMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_uhci0_intr_map"]
    #[inline(always)]
    pub fn uhci0_intr_map(&self) -> Uhci0IntrMapR {
        Uhci0IntrMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_uhci0_intr_map"]
    #[inline(always)]
    pub fn uhci0_intr_map(&mut self) -> Uhci0IntrMapW<'_, Uhci0IntrMapSpec> {
        Uhci0IntrMapW::new(self, 0)
    }
}
#[doc = "uchi0 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`uhci0_intr_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`uhci0_intr_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Uhci0IntrMapSpec;
impl crate::RegisterSpec for Uhci0IntrMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`uhci0_intr_map::R`](R) reader structure"]
impl crate::Readable for Uhci0IntrMapSpec {}
#[doc = "`write(|w| ..)` method takes [`uhci0_intr_map::W`](W) writer structure"]
impl crate::Writable for Uhci0IntrMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets UHCI0_INTR_MAP to value 0"]
impl crate::Resettable for Uhci0IntrMapSpec {}

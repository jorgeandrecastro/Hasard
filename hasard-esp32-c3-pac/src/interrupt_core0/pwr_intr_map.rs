#[doc = "Register `PWR_INTR_MAP` reader"]
pub type R = crate::R<PwrIntrMapSpec>;
#[doc = "Register `PWR_INTR_MAP` writer"]
pub type W = crate::W<PwrIntrMapSpec>;
#[doc = "Field `PWR_INTR_MAP` reader - reg_core0_pwr_intr_map"]
pub type PwrIntrMapR = crate::FieldReader;
#[doc = "Field `PWR_INTR_MAP` writer - reg_core0_pwr_intr_map"]
pub type PwrIntrMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_pwr_intr_map"]
    #[inline(always)]
    pub fn pwr_intr_map(&self) -> PwrIntrMapR {
        PwrIntrMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_pwr_intr_map"]
    #[inline(always)]
    pub fn pwr_intr_map(&mut self) -> PwrIntrMapW<'_, PwrIntrMapSpec> {
        PwrIntrMapW::new(self, 0)
    }
}
#[doc = "pwr intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_intr_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_intr_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PwrIntrMapSpec;
impl crate::RegisterSpec for PwrIntrMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pwr_intr_map::R`](R) reader structure"]
impl crate::Readable for PwrIntrMapSpec {}
#[doc = "`write(|w| ..)` method takes [`pwr_intr_map::W`](W) writer structure"]
impl crate::Writable for PwrIntrMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PWR_INTR_MAP to value 0"]
impl crate::Resettable for PwrIntrMapSpec {}

#[doc = "Register `CORE_0_AREA_PIF_1_MAX` reader"]
pub type R = crate::R<Core0AreaPif1MaxSpec>;
#[doc = "Register `CORE_0_AREA_PIF_1_MAX` writer"]
pub type W = crate::W<Core0AreaPif1MaxSpec>;
#[doc = "Field `CORE_0_AREA_PIF_1_MAX` reader - reg_core_0_area_pif_1_max"]
pub type Core0AreaPif1MaxR = crate::FieldReader<u32>;
#[doc = "Field `CORE_0_AREA_PIF_1_MAX` writer - reg_core_0_area_pif_1_max"]
pub type Core0AreaPif1MaxW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - reg_core_0_area_pif_1_max"]
    #[inline(always)]
    pub fn core_0_area_pif_1_max(&self) -> Core0AreaPif1MaxR {
        Core0AreaPif1MaxR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - reg_core_0_area_pif_1_max"]
    #[inline(always)]
    pub fn core_0_area_pif_1_max(&mut self) -> Core0AreaPif1MaxW<'_, Core0AreaPif1MaxSpec> {
        Core0AreaPif1MaxW::new(self, 0)
    }
}
#[doc = "ASSIST_DEBUG_CORE_0_AREA_PIF_1_MAX_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_area_pif_1_max::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_area_pif_1_max::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0AreaPif1MaxSpec;
impl crate::RegisterSpec for Core0AreaPif1MaxSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_0_area_pif_1_max::R`](R) reader structure"]
impl crate::Readable for Core0AreaPif1MaxSpec {}
#[doc = "`write(|w| ..)` method takes [`core_0_area_pif_1_max::W`](W) writer structure"]
impl crate::Writable for Core0AreaPif1MaxSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CORE_0_AREA_PIF_1_MAX to value 0"]
impl crate::Resettable for Core0AreaPif1MaxSpec {}

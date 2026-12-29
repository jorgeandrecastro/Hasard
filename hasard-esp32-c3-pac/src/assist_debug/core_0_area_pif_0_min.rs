#[doc = "Register `CORE_0_AREA_PIF_0_MIN` reader"]
pub type R = crate::R<Core0AreaPif0MinSpec>;
#[doc = "Register `CORE_0_AREA_PIF_0_MIN` writer"]
pub type W = crate::W<Core0AreaPif0MinSpec>;
#[doc = "Field `CORE_0_AREA_PIF_0_MIN` reader - reg_core_0_area_pif_0_min"]
pub type Core0AreaPif0MinR = crate::FieldReader<u32>;
#[doc = "Field `CORE_0_AREA_PIF_0_MIN` writer - reg_core_0_area_pif_0_min"]
pub type Core0AreaPif0MinW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - reg_core_0_area_pif_0_min"]
    #[inline(always)]
    pub fn core_0_area_pif_0_min(&self) -> Core0AreaPif0MinR {
        Core0AreaPif0MinR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - reg_core_0_area_pif_0_min"]
    #[inline(always)]
    pub fn core_0_area_pif_0_min(&mut self) -> Core0AreaPif0MinW<'_, Core0AreaPif0MinSpec> {
        Core0AreaPif0MinW::new(self, 0)
    }
}
#[doc = "ASSIST_DEBUG_CORE_0_AREA_PIF_0_MIN_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_area_pif_0_min::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_area_pif_0_min::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0AreaPif0MinSpec;
impl crate::RegisterSpec for Core0AreaPif0MinSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_0_area_pif_0_min::R`](R) reader structure"]
impl crate::Readable for Core0AreaPif0MinSpec {}
#[doc = "`write(|w| ..)` method takes [`core_0_area_pif_0_min::W`](W) writer structure"]
impl crate::Writable for Core0AreaPif0MinSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CORE_0_AREA_PIF_0_MIN to value 0xffff_ffff"]
impl crate::Resettable for Core0AreaPif0MinSpec {
    const RESET_VALUE: u32 = 0xffff_ffff;
}

#[doc = "Register `CORE_0_AREA_DRAM0_0_MAX` reader"]
pub type R = crate::R<Core0AreaDram0_0MaxSpec>;
#[doc = "Register `CORE_0_AREA_DRAM0_0_MAX` writer"]
pub type W = crate::W<Core0AreaDram0_0MaxSpec>;
#[doc = "Field `CORE_0_AREA_DRAM0_0_MAX` reader - reg_core_0_area_dram0_0_max"]
pub type Core0AreaDram0_0MaxR = crate::FieldReader<u32>;
#[doc = "Field `CORE_0_AREA_DRAM0_0_MAX` writer - reg_core_0_area_dram0_0_max"]
pub type Core0AreaDram0_0MaxW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - reg_core_0_area_dram0_0_max"]
    #[inline(always)]
    pub fn core_0_area_dram0_0_max(&self) -> Core0AreaDram0_0MaxR {
        Core0AreaDram0_0MaxR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - reg_core_0_area_dram0_0_max"]
    #[inline(always)]
    pub fn core_0_area_dram0_0_max(&mut self) -> Core0AreaDram0_0MaxW<'_, Core0AreaDram0_0MaxSpec> {
        Core0AreaDram0_0MaxW::new(self, 0)
    }
}
#[doc = "ASSIST_DEBUG_CORE_0_AREA_DRAM0_0_MAX_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_area_dram0_0_max::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_area_dram0_0_max::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0AreaDram0_0MaxSpec;
impl crate::RegisterSpec for Core0AreaDram0_0MaxSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_0_area_dram0_0_max::R`](R) reader structure"]
impl crate::Readable for Core0AreaDram0_0MaxSpec {}
#[doc = "`write(|w| ..)` method takes [`core_0_area_dram0_0_max::W`](W) writer structure"]
impl crate::Writable for Core0AreaDram0_0MaxSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CORE_0_AREA_DRAM0_0_MAX to value 0"]
impl crate::Resettable for Core0AreaDram0_0MaxSpec {}

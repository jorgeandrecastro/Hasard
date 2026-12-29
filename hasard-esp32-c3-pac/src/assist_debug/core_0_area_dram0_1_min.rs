#[doc = "Register `CORE_0_AREA_DRAM0_1_MIN` reader"]
pub type R = crate::R<Core0AreaDram0_1MinSpec>;
#[doc = "Register `CORE_0_AREA_DRAM0_1_MIN` writer"]
pub type W = crate::W<Core0AreaDram0_1MinSpec>;
#[doc = "Field `CORE_0_AREA_DRAM0_1_MIN` reader - reg_core_0_area_dram0_1_min"]
pub type Core0AreaDram0_1MinR = crate::FieldReader<u32>;
#[doc = "Field `CORE_0_AREA_DRAM0_1_MIN` writer - reg_core_0_area_dram0_1_min"]
pub type Core0AreaDram0_1MinW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - reg_core_0_area_dram0_1_min"]
    #[inline(always)]
    pub fn core_0_area_dram0_1_min(&self) -> Core0AreaDram0_1MinR {
        Core0AreaDram0_1MinR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - reg_core_0_area_dram0_1_min"]
    #[inline(always)]
    pub fn core_0_area_dram0_1_min(&mut self) -> Core0AreaDram0_1MinW<'_, Core0AreaDram0_1MinSpec> {
        Core0AreaDram0_1MinW::new(self, 0)
    }
}
#[doc = "ASSIST_DEBUG_CORE_0_AREA_DRAM0_1_MIN_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_area_dram0_1_min::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_area_dram0_1_min::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0AreaDram0_1MinSpec;
impl crate::RegisterSpec for Core0AreaDram0_1MinSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_0_area_dram0_1_min::R`](R) reader structure"]
impl crate::Readable for Core0AreaDram0_1MinSpec {}
#[doc = "`write(|w| ..)` method takes [`core_0_area_dram0_1_min::W`](W) writer structure"]
impl crate::Writable for Core0AreaDram0_1MinSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CORE_0_AREA_DRAM0_1_MIN to value 0xffff_ffff"]
impl crate::Resettable for Core0AreaDram0_1MinSpec {
    const RESET_VALUE: u32 = 0xffff_ffff;
}

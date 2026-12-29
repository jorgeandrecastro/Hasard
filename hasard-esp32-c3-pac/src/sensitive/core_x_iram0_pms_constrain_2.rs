#[doc = "Register `CORE_X_IRAM0_PMS_CONSTRAIN_2` reader"]
pub type R = crate::R<CoreXIram0PmsConstrain2Spec>;
#[doc = "Register `CORE_X_IRAM0_PMS_CONSTRAIN_2` writer"]
pub type W = crate::W<CoreXIram0PmsConstrain2Spec>;
#[doc = "Field `CORE_X_IRAM0_PMS_CONSTRAIN_SRAM_WORLD_0_PMS_0` reader - core_x_iram0_pms_constrain_sram_world_0_pms_0"]
pub type CoreXIram0PmsConstrainSramWorld0Pms0R = crate::FieldReader;
#[doc = "Field `CORE_X_IRAM0_PMS_CONSTRAIN_SRAM_WORLD_0_PMS_0` writer - core_x_iram0_pms_constrain_sram_world_0_pms_0"]
pub type CoreXIram0PmsConstrainSramWorld0Pms0W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `CORE_X_IRAM0_PMS_CONSTRAIN_SRAM_WORLD_0_PMS_1` reader - core_x_iram0_pms_constrain_sram_world_0_pms_1"]
pub type CoreXIram0PmsConstrainSramWorld0Pms1R = crate::FieldReader;
#[doc = "Field `CORE_X_IRAM0_PMS_CONSTRAIN_SRAM_WORLD_0_PMS_1` writer - core_x_iram0_pms_constrain_sram_world_0_pms_1"]
pub type CoreXIram0PmsConstrainSramWorld0Pms1W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `CORE_X_IRAM0_PMS_CONSTRAIN_SRAM_WORLD_0_PMS_2` reader - core_x_iram0_pms_constrain_sram_world_0_pms_2"]
pub type CoreXIram0PmsConstrainSramWorld0Pms2R = crate::FieldReader;
#[doc = "Field `CORE_X_IRAM0_PMS_CONSTRAIN_SRAM_WORLD_0_PMS_2` writer - core_x_iram0_pms_constrain_sram_world_0_pms_2"]
pub type CoreXIram0PmsConstrainSramWorld0Pms2W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `CORE_X_IRAM0_PMS_CONSTRAIN_SRAM_WORLD_0_PMS_3` reader - core_x_iram0_pms_constrain_sram_world_0_pms_3"]
pub type CoreXIram0PmsConstrainSramWorld0Pms3R = crate::FieldReader;
#[doc = "Field `CORE_X_IRAM0_PMS_CONSTRAIN_SRAM_WORLD_0_PMS_3` writer - core_x_iram0_pms_constrain_sram_world_0_pms_3"]
pub type CoreXIram0PmsConstrainSramWorld0Pms3W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `CORE_X_IRAM0_PMS_CONSTRAIN_SRAM_WORLD_0_CACHEDATAARRAY_PMS_0` reader - core_x_iram0_pms_constrain_sram_world_0_cachedataarray_pms_0"]
pub type CoreXIram0PmsConstrainSramWorld0CachedataarrayPms0R = crate::FieldReader;
#[doc = "Field `CORE_X_IRAM0_PMS_CONSTRAIN_SRAM_WORLD_0_CACHEDATAARRAY_PMS_0` writer - core_x_iram0_pms_constrain_sram_world_0_cachedataarray_pms_0"]
pub type CoreXIram0PmsConstrainSramWorld0CachedataarrayPms0W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `CORE_X_IRAM0_PMS_CONSTRAIN_ROM_WORLD_0_PMS` reader - core_x_iram0_pms_constrain_rom_world_0_pms"]
pub type CoreXIram0PmsConstrainRomWorld0PmsR = crate::FieldReader;
#[doc = "Field `CORE_X_IRAM0_PMS_CONSTRAIN_ROM_WORLD_0_PMS` writer - core_x_iram0_pms_constrain_rom_world_0_pms"]
pub type CoreXIram0PmsConstrainRomWorld0PmsW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
impl R {
    #[doc = "Bits 0:2 - core_x_iram0_pms_constrain_sram_world_0_pms_0"]
    #[inline(always)]
    pub fn core_x_iram0_pms_constrain_sram_world_0_pms_0(&self) -> CoreXIram0PmsConstrainSramWorld0Pms0R {
        CoreXIram0PmsConstrainSramWorld0Pms0R::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:5 - core_x_iram0_pms_constrain_sram_world_0_pms_1"]
    #[inline(always)]
    pub fn core_x_iram0_pms_constrain_sram_world_0_pms_1(&self) -> CoreXIram0PmsConstrainSramWorld0Pms1R {
        CoreXIram0PmsConstrainSramWorld0Pms1R::new(((self.bits >> 3) & 7) as u8)
    }
    #[doc = "Bits 6:8 - core_x_iram0_pms_constrain_sram_world_0_pms_2"]
    #[inline(always)]
    pub fn core_x_iram0_pms_constrain_sram_world_0_pms_2(&self) -> CoreXIram0PmsConstrainSramWorld0Pms2R {
        CoreXIram0PmsConstrainSramWorld0Pms2R::new(((self.bits >> 6) & 7) as u8)
    }
    #[doc = "Bits 9:11 - core_x_iram0_pms_constrain_sram_world_0_pms_3"]
    #[inline(always)]
    pub fn core_x_iram0_pms_constrain_sram_world_0_pms_3(&self) -> CoreXIram0PmsConstrainSramWorld0Pms3R {
        CoreXIram0PmsConstrainSramWorld0Pms3R::new(((self.bits >> 9) & 7) as u8)
    }
    #[doc = "Bits 12:14 - core_x_iram0_pms_constrain_sram_world_0_cachedataarray_pms_0"]
    #[inline(always)]
    pub fn core_x_iram0_pms_constrain_sram_world_0_cachedataarray_pms_0(
        &self,
    ) -> CoreXIram0PmsConstrainSramWorld0CachedataarrayPms0R {
        CoreXIram0PmsConstrainSramWorld0CachedataarrayPms0R::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bits 18:20 - core_x_iram0_pms_constrain_rom_world_0_pms"]
    #[inline(always)]
    pub fn core_x_iram0_pms_constrain_rom_world_0_pms(&self) -> CoreXIram0PmsConstrainRomWorld0PmsR {
        CoreXIram0PmsConstrainRomWorld0PmsR::new(((self.bits >> 18) & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:2 - core_x_iram0_pms_constrain_sram_world_0_pms_0"]
    #[inline(always)]
    pub fn core_x_iram0_pms_constrain_sram_world_0_pms_0(
        &mut self,
    ) -> CoreXIram0PmsConstrainSramWorld0Pms0W<'_, CoreXIram0PmsConstrain2Spec> {
        CoreXIram0PmsConstrainSramWorld0Pms0W::new(self, 0)
    }
    #[doc = "Bits 3:5 - core_x_iram0_pms_constrain_sram_world_0_pms_1"]
    #[inline(always)]
    pub fn core_x_iram0_pms_constrain_sram_world_0_pms_1(
        &mut self,
    ) -> CoreXIram0PmsConstrainSramWorld0Pms1W<'_, CoreXIram0PmsConstrain2Spec> {
        CoreXIram0PmsConstrainSramWorld0Pms1W::new(self, 3)
    }
    #[doc = "Bits 6:8 - core_x_iram0_pms_constrain_sram_world_0_pms_2"]
    #[inline(always)]
    pub fn core_x_iram0_pms_constrain_sram_world_0_pms_2(
        &mut self,
    ) -> CoreXIram0PmsConstrainSramWorld0Pms2W<'_, CoreXIram0PmsConstrain2Spec> {
        CoreXIram0PmsConstrainSramWorld0Pms2W::new(self, 6)
    }
    #[doc = "Bits 9:11 - core_x_iram0_pms_constrain_sram_world_0_pms_3"]
    #[inline(always)]
    pub fn core_x_iram0_pms_constrain_sram_world_0_pms_3(
        &mut self,
    ) -> CoreXIram0PmsConstrainSramWorld0Pms3W<'_, CoreXIram0PmsConstrain2Spec> {
        CoreXIram0PmsConstrainSramWorld0Pms3W::new(self, 9)
    }
    #[doc = "Bits 12:14 - core_x_iram0_pms_constrain_sram_world_0_cachedataarray_pms_0"]
    #[inline(always)]
    pub fn core_x_iram0_pms_constrain_sram_world_0_cachedataarray_pms_0(
        &mut self,
    ) -> CoreXIram0PmsConstrainSramWorld0CachedataarrayPms0W<'_, CoreXIram0PmsConstrain2Spec> {
        CoreXIram0PmsConstrainSramWorld0CachedataarrayPms0W::new(self, 12)
    }
    #[doc = "Bits 18:20 - core_x_iram0_pms_constrain_rom_world_0_pms"]
    #[inline(always)]
    pub fn core_x_iram0_pms_constrain_rom_world_0_pms(
        &mut self,
    ) -> CoreXIram0PmsConstrainRomWorld0PmsW<'_, CoreXIram0PmsConstrain2Spec> {
        CoreXIram0PmsConstrainRomWorld0PmsW::new(self, 18)
    }
}
#[doc = "SENSITIVE_CORE_X_IRAM0_PMS_CONSTRAIN_2_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_x_iram0_pms_constrain_2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_x_iram0_pms_constrain_2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CoreXIram0PmsConstrain2Spec;
impl crate::RegisterSpec for CoreXIram0PmsConstrain2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_x_iram0_pms_constrain_2::R`](R) reader structure"]
impl crate::Readable for CoreXIram0PmsConstrain2Spec {}
#[doc = "`write(|w| ..)` method takes [`core_x_iram0_pms_constrain_2::W`](W) writer structure"]
impl crate::Writable for CoreXIram0PmsConstrain2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CORE_X_IRAM0_PMS_CONSTRAIN_2 to value 0x001c_7fff"]
impl crate::Resettable for CoreXIram0PmsConstrain2Spec {
    const RESET_VALUE: u32 = 0x001c_7fff;
}

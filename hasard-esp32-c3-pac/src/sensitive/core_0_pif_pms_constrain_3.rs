#[doc = "Register `CORE_0_PIF_PMS_CONSTRAIN_3` reader"]
pub type R = crate::R<Core0PifPmsConstrain3Spec>;
#[doc = "Register `CORE_0_PIF_PMS_CONSTRAIN_3` writer"]
pub type W = crate::W<Core0PifPmsConstrain3Spec>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_SPI_2` reader - core_0_pif_pms_constrain_world_0_spi_2"]
pub type Core0PifPmsConstrainWorld0Spi2R = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_SPI_2` writer - core_0_pif_pms_constrain_world_0_spi_2"]
pub type Core0PifPmsConstrainWorld0Spi2W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_APB_CTRL` reader - core_0_pif_pms_constrain_world_0_apb_ctrl"]
pub type Core0PifPmsConstrainWorld0ApbCtrlR = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_APB_CTRL` writer - core_0_pif_pms_constrain_world_0_apb_ctrl"]
pub type Core0PifPmsConstrainWorld0ApbCtrlW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_CAN` reader - core_0_pif_pms_constrain_world_0_can"]
pub type Core0PifPmsConstrainWorld0CanR = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_CAN` writer - core_0_pif_pms_constrain_world_0_can"]
pub type Core0PifPmsConstrainWorld0CanW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_I2S1` reader - core_0_pif_pms_constrain_world_0_i2s1"]
pub type Core0PifPmsConstrainWorld0I2s1R = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_I2S1` writer - core_0_pif_pms_constrain_world_0_i2s1"]
pub type Core0PifPmsConstrainWorld0I2s1W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_RWBT` reader - core_0_pif_pms_constrain_world_0_rwbt"]
pub type Core0PifPmsConstrainWorld0RwbtR = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_RWBT` writer - core_0_pif_pms_constrain_world_0_rwbt"]
pub type Core0PifPmsConstrainWorld0RwbtW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_WIFIMAC` reader - core_0_pif_pms_constrain_world_0_wifimac"]
pub type Core0PifPmsConstrainWorld0WifimacR = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_WIFIMAC` writer - core_0_pif_pms_constrain_world_0_wifimac"]
pub type Core0PifPmsConstrainWorld0WifimacW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_PWR` reader - core_0_pif_pms_constrain_world_0_pwr"]
pub type Core0PifPmsConstrainWorld0PwrR = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_PWR` writer - core_0_pif_pms_constrain_world_0_pwr"]
pub type Core0PifPmsConstrainWorld0PwrW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:1 - core_0_pif_pms_constrain_world_0_spi_2"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_spi_2(&self) -> Core0PifPmsConstrainWorld0Spi2R {
        Core0PifPmsConstrainWorld0Spi2R::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 4:5 - core_0_pif_pms_constrain_world_0_apb_ctrl"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_apb_ctrl(&self) -> Core0PifPmsConstrainWorld0ApbCtrlR {
        Core0PifPmsConstrainWorld0ApbCtrlR::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 10:11 - core_0_pif_pms_constrain_world_0_can"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_can(&self) -> Core0PifPmsConstrainWorld0CanR {
        Core0PifPmsConstrainWorld0CanR::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 14:15 - core_0_pif_pms_constrain_world_0_i2s1"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_i2s1(&self) -> Core0PifPmsConstrainWorld0I2s1R {
        Core0PifPmsConstrainWorld0I2s1R::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 22:23 - core_0_pif_pms_constrain_world_0_rwbt"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_rwbt(&self) -> Core0PifPmsConstrainWorld0RwbtR {
        Core0PifPmsConstrainWorld0RwbtR::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bits 26:27 - core_0_pif_pms_constrain_world_0_wifimac"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_wifimac(&self) -> Core0PifPmsConstrainWorld0WifimacR {
        Core0PifPmsConstrainWorld0WifimacR::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 28:29 - core_0_pif_pms_constrain_world_0_pwr"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_pwr(&self) -> Core0PifPmsConstrainWorld0PwrR {
        Core0PifPmsConstrainWorld0PwrR::new(((self.bits >> 28) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - core_0_pif_pms_constrain_world_0_spi_2"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_spi_2(
        &mut self,
    ) -> Core0PifPmsConstrainWorld0Spi2W<'_, Core0PifPmsConstrain3Spec> {
        Core0PifPmsConstrainWorld0Spi2W::new(self, 0)
    }
    #[doc = "Bits 4:5 - core_0_pif_pms_constrain_world_0_apb_ctrl"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_apb_ctrl(
        &mut self,
    ) -> Core0PifPmsConstrainWorld0ApbCtrlW<'_, Core0PifPmsConstrain3Spec> {
        Core0PifPmsConstrainWorld0ApbCtrlW::new(self, 4)
    }
    #[doc = "Bits 10:11 - core_0_pif_pms_constrain_world_0_can"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_can(
        &mut self,
    ) -> Core0PifPmsConstrainWorld0CanW<'_, Core0PifPmsConstrain3Spec> {
        Core0PifPmsConstrainWorld0CanW::new(self, 10)
    }
    #[doc = "Bits 14:15 - core_0_pif_pms_constrain_world_0_i2s1"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_i2s1(
        &mut self,
    ) -> Core0PifPmsConstrainWorld0I2s1W<'_, Core0PifPmsConstrain3Spec> {
        Core0PifPmsConstrainWorld0I2s1W::new(self, 14)
    }
    #[doc = "Bits 22:23 - core_0_pif_pms_constrain_world_0_rwbt"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_rwbt(
        &mut self,
    ) -> Core0PifPmsConstrainWorld0RwbtW<'_, Core0PifPmsConstrain3Spec> {
        Core0PifPmsConstrainWorld0RwbtW::new(self, 22)
    }
    #[doc = "Bits 26:27 - core_0_pif_pms_constrain_world_0_wifimac"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_wifimac(
        &mut self,
    ) -> Core0PifPmsConstrainWorld0WifimacW<'_, Core0PifPmsConstrain3Spec> {
        Core0PifPmsConstrainWorld0WifimacW::new(self, 26)
    }
    #[doc = "Bits 28:29 - core_0_pif_pms_constrain_world_0_pwr"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_pwr(
        &mut self,
    ) -> Core0PifPmsConstrainWorld0PwrW<'_, Core0PifPmsConstrain3Spec> {
        Core0PifPmsConstrainWorld0PwrW::new(self, 28)
    }
}
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_3_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_constrain_3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_pif_pms_constrain_3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0PifPmsConstrain3Spec;
impl crate::RegisterSpec for Core0PifPmsConstrain3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_0_pif_pms_constrain_3::R`](R) reader structure"]
impl crate::Readable for Core0PifPmsConstrain3Spec {}
#[doc = "`write(|w| ..)` method takes [`core_0_pif_pms_constrain_3::W`](W) writer structure"]
impl crate::Writable for Core0PifPmsConstrain3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CORE_0_PIF_PMS_CONSTRAIN_3 to value 0x3cc0_cc33"]
impl crate::Resettable for Core0PifPmsConstrain3Spec {
    const RESET_VALUE: u32 = 0x3cc0_cc33;
}

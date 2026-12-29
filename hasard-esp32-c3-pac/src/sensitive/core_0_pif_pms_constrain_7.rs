#[doc = "Register `CORE_0_PIF_PMS_CONSTRAIN_7` reader"]
pub type R = crate::R<Core0PifPmsConstrain7Spec>;
#[doc = "Register `CORE_0_PIF_PMS_CONSTRAIN_7` writer"]
pub type W = crate::W<Core0PifPmsConstrain7Spec>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_SPI_2` reader - core_0_pif_pms_constrain_world_1_spi_2"]
pub type Core0PifPmsConstrainWorld1Spi2R = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_SPI_2` writer - core_0_pif_pms_constrain_world_1_spi_2"]
pub type Core0PifPmsConstrainWorld1Spi2W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_APB_CTRL` reader - core_0_pif_pms_constrain_world_1_apb_ctrl"]
pub type Core0PifPmsConstrainWorld1ApbCtrlR = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_APB_CTRL` writer - core_0_pif_pms_constrain_world_1_apb_ctrl"]
pub type Core0PifPmsConstrainWorld1ApbCtrlW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_CAN` reader - core_0_pif_pms_constrain_world_1_can"]
pub type Core0PifPmsConstrainWorld1CanR = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_CAN` writer - core_0_pif_pms_constrain_world_1_can"]
pub type Core0PifPmsConstrainWorld1CanW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_I2S1` reader - core_0_pif_pms_constrain_world_1_i2s1"]
pub type Core0PifPmsConstrainWorld1I2s1R = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_I2S1` writer - core_0_pif_pms_constrain_world_1_i2s1"]
pub type Core0PifPmsConstrainWorld1I2s1W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_RWBT` reader - core_0_pif_pms_constrain_world_1_rwbt"]
pub type Core0PifPmsConstrainWorld1RwbtR = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_RWBT` writer - core_0_pif_pms_constrain_world_1_rwbt"]
pub type Core0PifPmsConstrainWorld1RwbtW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_WIFIMAC` reader - core_0_pif_pms_constrain_world_1_wifimac"]
pub type Core0PifPmsConstrainWorld1WifimacR = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_WIFIMAC` writer - core_0_pif_pms_constrain_world_1_wifimac"]
pub type Core0PifPmsConstrainWorld1WifimacW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_PWR` reader - core_0_pif_pms_constrain_world_1_pwr"]
pub type Core0PifPmsConstrainWorld1PwrR = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_PWR` writer - core_0_pif_pms_constrain_world_1_pwr"]
pub type Core0PifPmsConstrainWorld1PwrW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:1 - core_0_pif_pms_constrain_world_1_spi_2"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_spi_2(&self) -> Core0PifPmsConstrainWorld1Spi2R {
        Core0PifPmsConstrainWorld1Spi2R::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 4:5 - core_0_pif_pms_constrain_world_1_apb_ctrl"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_apb_ctrl(&self) -> Core0PifPmsConstrainWorld1ApbCtrlR {
        Core0PifPmsConstrainWorld1ApbCtrlR::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 10:11 - core_0_pif_pms_constrain_world_1_can"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_can(&self) -> Core0PifPmsConstrainWorld1CanR {
        Core0PifPmsConstrainWorld1CanR::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 14:15 - core_0_pif_pms_constrain_world_1_i2s1"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_i2s1(&self) -> Core0PifPmsConstrainWorld1I2s1R {
        Core0PifPmsConstrainWorld1I2s1R::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 22:23 - core_0_pif_pms_constrain_world_1_rwbt"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_rwbt(&self) -> Core0PifPmsConstrainWorld1RwbtR {
        Core0PifPmsConstrainWorld1RwbtR::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bits 26:27 - core_0_pif_pms_constrain_world_1_wifimac"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_wifimac(&self) -> Core0PifPmsConstrainWorld1WifimacR {
        Core0PifPmsConstrainWorld1WifimacR::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 28:29 - core_0_pif_pms_constrain_world_1_pwr"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_pwr(&self) -> Core0PifPmsConstrainWorld1PwrR {
        Core0PifPmsConstrainWorld1PwrR::new(((self.bits >> 28) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - core_0_pif_pms_constrain_world_1_spi_2"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_spi_2(
        &mut self,
    ) -> Core0PifPmsConstrainWorld1Spi2W<'_, Core0PifPmsConstrain7Spec> {
        Core0PifPmsConstrainWorld1Spi2W::new(self, 0)
    }
    #[doc = "Bits 4:5 - core_0_pif_pms_constrain_world_1_apb_ctrl"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_apb_ctrl(
        &mut self,
    ) -> Core0PifPmsConstrainWorld1ApbCtrlW<'_, Core0PifPmsConstrain7Spec> {
        Core0PifPmsConstrainWorld1ApbCtrlW::new(self, 4)
    }
    #[doc = "Bits 10:11 - core_0_pif_pms_constrain_world_1_can"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_can(
        &mut self,
    ) -> Core0PifPmsConstrainWorld1CanW<'_, Core0PifPmsConstrain7Spec> {
        Core0PifPmsConstrainWorld1CanW::new(self, 10)
    }
    #[doc = "Bits 14:15 - core_0_pif_pms_constrain_world_1_i2s1"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_i2s1(
        &mut self,
    ) -> Core0PifPmsConstrainWorld1I2s1W<'_, Core0PifPmsConstrain7Spec> {
        Core0PifPmsConstrainWorld1I2s1W::new(self, 14)
    }
    #[doc = "Bits 22:23 - core_0_pif_pms_constrain_world_1_rwbt"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_rwbt(
        &mut self,
    ) -> Core0PifPmsConstrainWorld1RwbtW<'_, Core0PifPmsConstrain7Spec> {
        Core0PifPmsConstrainWorld1RwbtW::new(self, 22)
    }
    #[doc = "Bits 26:27 - core_0_pif_pms_constrain_world_1_wifimac"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_wifimac(
        &mut self,
    ) -> Core0PifPmsConstrainWorld1WifimacW<'_, Core0PifPmsConstrain7Spec> {
        Core0PifPmsConstrainWorld1WifimacW::new(self, 26)
    }
    #[doc = "Bits 28:29 - core_0_pif_pms_constrain_world_1_pwr"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_pwr(
        &mut self,
    ) -> Core0PifPmsConstrainWorld1PwrW<'_, Core0PifPmsConstrain7Spec> {
        Core0PifPmsConstrainWorld1PwrW::new(self, 28)
    }
}
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_7_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_constrain_7::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_pif_pms_constrain_7::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0PifPmsConstrain7Spec;
impl crate::RegisterSpec for Core0PifPmsConstrain7Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_0_pif_pms_constrain_7::R`](R) reader structure"]
impl crate::Readable for Core0PifPmsConstrain7Spec {}
#[doc = "`write(|w| ..)` method takes [`core_0_pif_pms_constrain_7::W`](W) writer structure"]
impl crate::Writable for Core0PifPmsConstrain7Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CORE_0_PIF_PMS_CONSTRAIN_7 to value 0x3cc0_cc33"]
impl crate::Resettable for Core0PifPmsConstrain7Spec {
    const RESET_VALUE: u32 = 0x3cc0_cc33;
}

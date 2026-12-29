#[doc = "Register `CORE_0_PIF_PMS_CONSTRAIN_2` reader"]
pub type R = crate::R<Core0PifPmsConstrain2Spec>;
#[doc = "Register `CORE_0_PIF_PMS_CONSTRAIN_2` writer"]
pub type W = crate::W<Core0PifPmsConstrain2Spec>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_BT` reader - core_0_pif_pms_constrain_world_0_bt"]
pub type Core0PifPmsConstrainWorld0BtR = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_BT` writer - core_0_pif_pms_constrain_world_0_bt"]
pub type Core0PifPmsConstrainWorld0BtW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_I2C_EXT0` reader - core_0_pif_pms_constrain_world_0_i2c_ext0"]
pub type Core0PifPmsConstrainWorld0I2cExt0R = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_I2C_EXT0` writer - core_0_pif_pms_constrain_world_0_i2c_ext0"]
pub type Core0PifPmsConstrainWorld0I2cExt0W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_UHCI0` reader - core_0_pif_pms_constrain_world_0_uhci0"]
pub type Core0PifPmsConstrainWorld0Uhci0R = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_UHCI0` writer - core_0_pif_pms_constrain_world_0_uhci0"]
pub type Core0PifPmsConstrainWorld0Uhci0W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_RMT` reader - core_0_pif_pms_constrain_world_0_rmt"]
pub type Core0PifPmsConstrainWorld0RmtR = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_RMT` writer - core_0_pif_pms_constrain_world_0_rmt"]
pub type Core0PifPmsConstrainWorld0RmtW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_LEDC` reader - core_0_pif_pms_constrain_world_0_ledc"]
pub type Core0PifPmsConstrainWorld0LedcR = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_LEDC` writer - core_0_pif_pms_constrain_world_0_ledc"]
pub type Core0PifPmsConstrainWorld0LedcW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_BB` reader - core_0_pif_pms_constrain_world_0_bb"]
pub type Core0PifPmsConstrainWorld0BbR = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_BB` writer - core_0_pif_pms_constrain_world_0_bb"]
pub type Core0PifPmsConstrainWorld0BbW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_TIMERGROUP` reader - core_0_pif_pms_constrain_world_0_timergroup"]
pub type Core0PifPmsConstrainWorld0TimergroupR = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_TIMERGROUP` writer - core_0_pif_pms_constrain_world_0_timergroup"]
pub type Core0PifPmsConstrainWorld0TimergroupW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_TIMERGROUP1` reader - core_0_pif_pms_constrain_world_0_timergroup1"]
pub type Core0PifPmsConstrainWorld0Timergroup1R = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_TIMERGROUP1` writer - core_0_pif_pms_constrain_world_0_timergroup1"]
pub type Core0PifPmsConstrainWorld0Timergroup1W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_SYSTIMER` reader - core_0_pif_pms_constrain_world_0_systimer"]
pub type Core0PifPmsConstrainWorld0SystimerR = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_0_SYSTIMER` writer - core_0_pif_pms_constrain_world_0_systimer"]
pub type Core0PifPmsConstrainWorld0SystimerW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:1 - core_0_pif_pms_constrain_world_0_bt"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_bt(&self) -> Core0PifPmsConstrainWorld0BtR {
        Core0PifPmsConstrainWorld0BtR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 4:5 - core_0_pif_pms_constrain_world_0_i2c_ext0"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_i2c_ext0(&self) -> Core0PifPmsConstrainWorld0I2cExt0R {
        Core0PifPmsConstrainWorld0I2cExt0R::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - core_0_pif_pms_constrain_world_0_uhci0"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_uhci0(&self) -> Core0PifPmsConstrainWorld0Uhci0R {
        Core0PifPmsConstrainWorld0Uhci0R::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 10:11 - core_0_pif_pms_constrain_world_0_rmt"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_rmt(&self) -> Core0PifPmsConstrainWorld0RmtR {
        Core0PifPmsConstrainWorld0RmtR::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 16:17 - core_0_pif_pms_constrain_world_0_ledc"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_ledc(&self) -> Core0PifPmsConstrainWorld0LedcR {
        Core0PifPmsConstrainWorld0LedcR::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 22:23 - core_0_pif_pms_constrain_world_0_bb"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_bb(&self) -> Core0PifPmsConstrainWorld0BbR {
        Core0PifPmsConstrainWorld0BbR::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bits 26:27 - core_0_pif_pms_constrain_world_0_timergroup"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_timergroup(&self) -> Core0PifPmsConstrainWorld0TimergroupR {
        Core0PifPmsConstrainWorld0TimergroupR::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 28:29 - core_0_pif_pms_constrain_world_0_timergroup1"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_timergroup1(&self) -> Core0PifPmsConstrainWorld0Timergroup1R {
        Core0PifPmsConstrainWorld0Timergroup1R::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bits 30:31 - core_0_pif_pms_constrain_world_0_systimer"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_systimer(&self) -> Core0PifPmsConstrainWorld0SystimerR {
        Core0PifPmsConstrainWorld0SystimerR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - core_0_pif_pms_constrain_world_0_bt"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_bt(
        &mut self,
    ) -> Core0PifPmsConstrainWorld0BtW<'_, Core0PifPmsConstrain2Spec> {
        Core0PifPmsConstrainWorld0BtW::new(self, 0)
    }
    #[doc = "Bits 4:5 - core_0_pif_pms_constrain_world_0_i2c_ext0"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_i2c_ext0(
        &mut self,
    ) -> Core0PifPmsConstrainWorld0I2cExt0W<'_, Core0PifPmsConstrain2Spec> {
        Core0PifPmsConstrainWorld0I2cExt0W::new(self, 4)
    }
    #[doc = "Bits 6:7 - core_0_pif_pms_constrain_world_0_uhci0"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_uhci0(
        &mut self,
    ) -> Core0PifPmsConstrainWorld0Uhci0W<'_, Core0PifPmsConstrain2Spec> {
        Core0PifPmsConstrainWorld0Uhci0W::new(self, 6)
    }
    #[doc = "Bits 10:11 - core_0_pif_pms_constrain_world_0_rmt"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_rmt(
        &mut self,
    ) -> Core0PifPmsConstrainWorld0RmtW<'_, Core0PifPmsConstrain2Spec> {
        Core0PifPmsConstrainWorld0RmtW::new(self, 10)
    }
    #[doc = "Bits 16:17 - core_0_pif_pms_constrain_world_0_ledc"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_ledc(
        &mut self,
    ) -> Core0PifPmsConstrainWorld0LedcW<'_, Core0PifPmsConstrain2Spec> {
        Core0PifPmsConstrainWorld0LedcW::new(self, 16)
    }
    #[doc = "Bits 22:23 - core_0_pif_pms_constrain_world_0_bb"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_bb(
        &mut self,
    ) -> Core0PifPmsConstrainWorld0BbW<'_, Core0PifPmsConstrain2Spec> {
        Core0PifPmsConstrainWorld0BbW::new(self, 22)
    }
    #[doc = "Bits 26:27 - core_0_pif_pms_constrain_world_0_timergroup"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_timergroup(
        &mut self,
    ) -> Core0PifPmsConstrainWorld0TimergroupW<'_, Core0PifPmsConstrain2Spec> {
        Core0PifPmsConstrainWorld0TimergroupW::new(self, 26)
    }
    #[doc = "Bits 28:29 - core_0_pif_pms_constrain_world_0_timergroup1"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_timergroup1(
        &mut self,
    ) -> Core0PifPmsConstrainWorld0Timergroup1W<'_, Core0PifPmsConstrain2Spec> {
        Core0PifPmsConstrainWorld0Timergroup1W::new(self, 28)
    }
    #[doc = "Bits 30:31 - core_0_pif_pms_constrain_world_0_systimer"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_0_systimer(
        &mut self,
    ) -> Core0PifPmsConstrainWorld0SystimerW<'_, Core0PifPmsConstrain2Spec> {
        Core0PifPmsConstrainWorld0SystimerW::new(self, 30)
    }
}
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_2_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_constrain_2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_pif_pms_constrain_2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0PifPmsConstrain2Spec;
impl crate::RegisterSpec for Core0PifPmsConstrain2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_0_pif_pms_constrain_2::R`](R) reader structure"]
impl crate::Readable for Core0PifPmsConstrain2Spec {}
#[doc = "`write(|w| ..)` method takes [`core_0_pif_pms_constrain_2::W`](W) writer structure"]
impl crate::Writable for Core0PifPmsConstrain2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CORE_0_PIF_PMS_CONSTRAIN_2 to value 0xfcc3_0cf3"]
impl crate::Resettable for Core0PifPmsConstrain2Spec {
    const RESET_VALUE: u32 = 0xfcc3_0cf3;
}

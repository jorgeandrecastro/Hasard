#[doc = "Register `CORE_0_PIF_PMS_CONSTRAIN_6` reader"]
pub type R = crate::R<Core0PifPmsConstrain6Spec>;
#[doc = "Register `CORE_0_PIF_PMS_CONSTRAIN_6` writer"]
pub type W = crate::W<Core0PifPmsConstrain6Spec>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_BT` reader - core_0_pif_pms_constrain_world_1_bt"]
pub type Core0PifPmsConstrainWorld1BtR = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_BT` writer - core_0_pif_pms_constrain_world_1_bt"]
pub type Core0PifPmsConstrainWorld1BtW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_I2C_EXT0` reader - core_0_pif_pms_constrain_world_1_i2c_ext0"]
pub type Core0PifPmsConstrainWorld1I2cExt0R = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_I2C_EXT0` writer - core_0_pif_pms_constrain_world_1_i2c_ext0"]
pub type Core0PifPmsConstrainWorld1I2cExt0W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_UHCI0` reader - core_0_pif_pms_constrain_world_1_uhci0"]
pub type Core0PifPmsConstrainWorld1Uhci0R = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_UHCI0` writer - core_0_pif_pms_constrain_world_1_uhci0"]
pub type Core0PifPmsConstrainWorld1Uhci0W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_RMT` reader - core_0_pif_pms_constrain_world_1_rmt"]
pub type Core0PifPmsConstrainWorld1RmtR = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_RMT` writer - core_0_pif_pms_constrain_world_1_rmt"]
pub type Core0PifPmsConstrainWorld1RmtW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_LEDC` reader - core_0_pif_pms_constrain_world_1_ledc"]
pub type Core0PifPmsConstrainWorld1LedcR = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_LEDC` writer - core_0_pif_pms_constrain_world_1_ledc"]
pub type Core0PifPmsConstrainWorld1LedcW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_BB` reader - core_0_pif_pms_constrain_world_1_bb"]
pub type Core0PifPmsConstrainWorld1BbR = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_BB` writer - core_0_pif_pms_constrain_world_1_bb"]
pub type Core0PifPmsConstrainWorld1BbW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_TIMERGROUP` reader - core_0_pif_pms_constrain_world_1_timergroup"]
pub type Core0PifPmsConstrainWorld1TimergroupR = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_TIMERGROUP` writer - core_0_pif_pms_constrain_world_1_timergroup"]
pub type Core0PifPmsConstrainWorld1TimergroupW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_TIMERGROUP1` reader - core_0_pif_pms_constrain_world_1_timergroup1"]
pub type Core0PifPmsConstrainWorld1Timergroup1R = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_TIMERGROUP1` writer - core_0_pif_pms_constrain_world_1_timergroup1"]
pub type Core0PifPmsConstrainWorld1Timergroup1W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_SYSTIMER` reader - core_0_pif_pms_constrain_world_1_systimer"]
pub type Core0PifPmsConstrainWorld1SystimerR = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_WORLD_1_SYSTIMER` writer - core_0_pif_pms_constrain_world_1_systimer"]
pub type Core0PifPmsConstrainWorld1SystimerW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:1 - core_0_pif_pms_constrain_world_1_bt"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_bt(&self) -> Core0PifPmsConstrainWorld1BtR {
        Core0PifPmsConstrainWorld1BtR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 4:5 - core_0_pif_pms_constrain_world_1_i2c_ext0"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_i2c_ext0(&self) -> Core0PifPmsConstrainWorld1I2cExt0R {
        Core0PifPmsConstrainWorld1I2cExt0R::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - core_0_pif_pms_constrain_world_1_uhci0"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_uhci0(&self) -> Core0PifPmsConstrainWorld1Uhci0R {
        Core0PifPmsConstrainWorld1Uhci0R::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 10:11 - core_0_pif_pms_constrain_world_1_rmt"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_rmt(&self) -> Core0PifPmsConstrainWorld1RmtR {
        Core0PifPmsConstrainWorld1RmtR::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 16:17 - core_0_pif_pms_constrain_world_1_ledc"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_ledc(&self) -> Core0PifPmsConstrainWorld1LedcR {
        Core0PifPmsConstrainWorld1LedcR::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 22:23 - core_0_pif_pms_constrain_world_1_bb"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_bb(&self) -> Core0PifPmsConstrainWorld1BbR {
        Core0PifPmsConstrainWorld1BbR::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bits 26:27 - core_0_pif_pms_constrain_world_1_timergroup"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_timergroup(&self) -> Core0PifPmsConstrainWorld1TimergroupR {
        Core0PifPmsConstrainWorld1TimergroupR::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 28:29 - core_0_pif_pms_constrain_world_1_timergroup1"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_timergroup1(&self) -> Core0PifPmsConstrainWorld1Timergroup1R {
        Core0PifPmsConstrainWorld1Timergroup1R::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bits 30:31 - core_0_pif_pms_constrain_world_1_systimer"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_systimer(&self) -> Core0PifPmsConstrainWorld1SystimerR {
        Core0PifPmsConstrainWorld1SystimerR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - core_0_pif_pms_constrain_world_1_bt"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_bt(
        &mut self,
    ) -> Core0PifPmsConstrainWorld1BtW<'_, Core0PifPmsConstrain6Spec> {
        Core0PifPmsConstrainWorld1BtW::new(self, 0)
    }
    #[doc = "Bits 4:5 - core_0_pif_pms_constrain_world_1_i2c_ext0"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_i2c_ext0(
        &mut self,
    ) -> Core0PifPmsConstrainWorld1I2cExt0W<'_, Core0PifPmsConstrain6Spec> {
        Core0PifPmsConstrainWorld1I2cExt0W::new(self, 4)
    }
    #[doc = "Bits 6:7 - core_0_pif_pms_constrain_world_1_uhci0"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_uhci0(
        &mut self,
    ) -> Core0PifPmsConstrainWorld1Uhci0W<'_, Core0PifPmsConstrain6Spec> {
        Core0PifPmsConstrainWorld1Uhci0W::new(self, 6)
    }
    #[doc = "Bits 10:11 - core_0_pif_pms_constrain_world_1_rmt"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_rmt(
        &mut self,
    ) -> Core0PifPmsConstrainWorld1RmtW<'_, Core0PifPmsConstrain6Spec> {
        Core0PifPmsConstrainWorld1RmtW::new(self, 10)
    }
    #[doc = "Bits 16:17 - core_0_pif_pms_constrain_world_1_ledc"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_ledc(
        &mut self,
    ) -> Core0PifPmsConstrainWorld1LedcW<'_, Core0PifPmsConstrain6Spec> {
        Core0PifPmsConstrainWorld1LedcW::new(self, 16)
    }
    #[doc = "Bits 22:23 - core_0_pif_pms_constrain_world_1_bb"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_bb(
        &mut self,
    ) -> Core0PifPmsConstrainWorld1BbW<'_, Core0PifPmsConstrain6Spec> {
        Core0PifPmsConstrainWorld1BbW::new(self, 22)
    }
    #[doc = "Bits 26:27 - core_0_pif_pms_constrain_world_1_timergroup"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_timergroup(
        &mut self,
    ) -> Core0PifPmsConstrainWorld1TimergroupW<'_, Core0PifPmsConstrain6Spec> {
        Core0PifPmsConstrainWorld1TimergroupW::new(self, 26)
    }
    #[doc = "Bits 28:29 - core_0_pif_pms_constrain_world_1_timergroup1"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_timergroup1(
        &mut self,
    ) -> Core0PifPmsConstrainWorld1Timergroup1W<'_, Core0PifPmsConstrain6Spec> {
        Core0PifPmsConstrainWorld1Timergroup1W::new(self, 28)
    }
    #[doc = "Bits 30:31 - core_0_pif_pms_constrain_world_1_systimer"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_systimer(
        &mut self,
    ) -> Core0PifPmsConstrainWorld1SystimerW<'_, Core0PifPmsConstrain6Spec> {
        Core0PifPmsConstrainWorld1SystimerW::new(self, 30)
    }
}
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_6_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_constrain_6::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_pif_pms_constrain_6::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0PifPmsConstrain6Spec;
impl crate::RegisterSpec for Core0PifPmsConstrain6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_0_pif_pms_constrain_6::R`](R) reader structure"]
impl crate::Readable for Core0PifPmsConstrain6Spec {}
#[doc = "`write(|w| ..)` method takes [`core_0_pif_pms_constrain_6::W`](W) writer structure"]
impl crate::Writable for Core0PifPmsConstrain6Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CORE_0_PIF_PMS_CONSTRAIN_6 to value 0xfcc3_0cf3"]
impl crate::Resettable for Core0PifPmsConstrain6Spec {
    const RESET_VALUE: u32 = 0xfcc3_0cf3;
}

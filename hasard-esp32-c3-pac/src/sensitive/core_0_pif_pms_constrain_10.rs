#[doc = "Register `CORE_0_PIF_PMS_CONSTRAIN_10` reader"]
pub type R = crate::R<Core0PifPmsConstrain10Spec>;
#[doc = "Register `CORE_0_PIF_PMS_CONSTRAIN_10` writer"]
pub type W = crate::W<Core0PifPmsConstrain10Spec>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_RTCFAST_WORLD_0_L` reader - core_0_pif_pms_constrain_rtcfast_world_0_l"]
pub type Core0PifPmsConstrainRtcfastWorld0LR = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_RTCFAST_WORLD_0_L` writer - core_0_pif_pms_constrain_rtcfast_world_0_l"]
pub type Core0PifPmsConstrainRtcfastWorld0LW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_RTCFAST_WORLD_0_H` reader - core_0_pif_pms_constrain_rtcfast_world_0_h"]
pub type Core0PifPmsConstrainRtcfastWorld0HR = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_RTCFAST_WORLD_0_H` writer - core_0_pif_pms_constrain_rtcfast_world_0_h"]
pub type Core0PifPmsConstrainRtcfastWorld0HW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_RTCFAST_WORLD_1_L` reader - core_0_pif_pms_constrain_rtcfast_world_1_l"]
pub type Core0PifPmsConstrainRtcfastWorld1LR = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_RTCFAST_WORLD_1_L` writer - core_0_pif_pms_constrain_rtcfast_world_1_l"]
pub type Core0PifPmsConstrainRtcfastWorld1LW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_RTCFAST_WORLD_1_H` reader - core_0_pif_pms_constrain_rtcfast_world_1_h"]
pub type Core0PifPmsConstrainRtcfastWorld1HR = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_RTCFAST_WORLD_1_H` writer - core_0_pif_pms_constrain_rtcfast_world_1_h"]
pub type Core0PifPmsConstrainRtcfastWorld1HW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
impl R {
    #[doc = "Bits 0:2 - core_0_pif_pms_constrain_rtcfast_world_0_l"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_rtcfast_world_0_l(&self) -> Core0PifPmsConstrainRtcfastWorld0LR {
        Core0PifPmsConstrainRtcfastWorld0LR::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:5 - core_0_pif_pms_constrain_rtcfast_world_0_h"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_rtcfast_world_0_h(&self) -> Core0PifPmsConstrainRtcfastWorld0HR {
        Core0PifPmsConstrainRtcfastWorld0HR::new(((self.bits >> 3) & 7) as u8)
    }
    #[doc = "Bits 6:8 - core_0_pif_pms_constrain_rtcfast_world_1_l"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_rtcfast_world_1_l(&self) -> Core0PifPmsConstrainRtcfastWorld1LR {
        Core0PifPmsConstrainRtcfastWorld1LR::new(((self.bits >> 6) & 7) as u8)
    }
    #[doc = "Bits 9:11 - core_0_pif_pms_constrain_rtcfast_world_1_h"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_rtcfast_world_1_h(&self) -> Core0PifPmsConstrainRtcfastWorld1HR {
        Core0PifPmsConstrainRtcfastWorld1HR::new(((self.bits >> 9) & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:2 - core_0_pif_pms_constrain_rtcfast_world_0_l"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_rtcfast_world_0_l(
        &mut self,
    ) -> Core0PifPmsConstrainRtcfastWorld0LW<'_, Core0PifPmsConstrain10Spec> {
        Core0PifPmsConstrainRtcfastWorld0LW::new(self, 0)
    }
    #[doc = "Bits 3:5 - core_0_pif_pms_constrain_rtcfast_world_0_h"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_rtcfast_world_0_h(
        &mut self,
    ) -> Core0PifPmsConstrainRtcfastWorld0HW<'_, Core0PifPmsConstrain10Spec> {
        Core0PifPmsConstrainRtcfastWorld0HW::new(self, 3)
    }
    #[doc = "Bits 6:8 - core_0_pif_pms_constrain_rtcfast_world_1_l"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_rtcfast_world_1_l(
        &mut self,
    ) -> Core0PifPmsConstrainRtcfastWorld1LW<'_, Core0PifPmsConstrain10Spec> {
        Core0PifPmsConstrainRtcfastWorld1LW::new(self, 6)
    }
    #[doc = "Bits 9:11 - core_0_pif_pms_constrain_rtcfast_world_1_h"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_rtcfast_world_1_h(
        &mut self,
    ) -> Core0PifPmsConstrainRtcfastWorld1HW<'_, Core0PifPmsConstrain10Spec> {
        Core0PifPmsConstrainRtcfastWorld1HW::new(self, 9)
    }
}
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_10_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_constrain_10::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_pif_pms_constrain_10::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0PifPmsConstrain10Spec;
impl crate::RegisterSpec for Core0PifPmsConstrain10Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_0_pif_pms_constrain_10::R`](R) reader structure"]
impl crate::Readable for Core0PifPmsConstrain10Spec {}
#[doc = "`write(|w| ..)` method takes [`core_0_pif_pms_constrain_10::W`](W) writer structure"]
impl crate::Writable for Core0PifPmsConstrain10Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CORE_0_PIF_PMS_CONSTRAIN_10 to value 0x0fff"]
impl crate::Resettable for Core0PifPmsConstrain10Spec {
    const RESET_VALUE: u32 = 0x0fff;
}

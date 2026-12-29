#[doc = "Register `CORE_0_PIF_PMS_MONITOR_4` reader"]
pub type R = crate::R<Core0PifPmsMonitor4Spec>;
#[doc = "Register `CORE_0_PIF_PMS_MONITOR_4` writer"]
pub type W = crate::W<Core0PifPmsMonitor4Spec>;
#[doc = "Field `CORE_0_PIF_PMS_MONITOR_NONWORD_VIOLATE_CLR` reader - core_0_pif_pms_monitor_nonword_violate_clr"]
pub type Core0PifPmsMonitorNonwordViolateClrR = crate::BitReader;
#[doc = "Field `CORE_0_PIF_PMS_MONITOR_NONWORD_VIOLATE_CLR` writer - core_0_pif_pms_monitor_nonword_violate_clr"]
pub type Core0PifPmsMonitorNonwordViolateClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CORE_0_PIF_PMS_MONITOR_NONWORD_VIOLATE_EN` reader - core_0_pif_pms_monitor_nonword_violate_en"]
pub type Core0PifPmsMonitorNonwordViolateEnR = crate::BitReader;
#[doc = "Field `CORE_0_PIF_PMS_MONITOR_NONWORD_VIOLATE_EN` writer - core_0_pif_pms_monitor_nonword_violate_en"]
pub type Core0PifPmsMonitorNonwordViolateEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - core_0_pif_pms_monitor_nonword_violate_clr"]
    #[inline(always)]
    pub fn core_0_pif_pms_monitor_nonword_violate_clr(&self) -> Core0PifPmsMonitorNonwordViolateClrR {
        Core0PifPmsMonitorNonwordViolateClrR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - core_0_pif_pms_monitor_nonword_violate_en"]
    #[inline(always)]
    pub fn core_0_pif_pms_monitor_nonword_violate_en(&self) -> Core0PifPmsMonitorNonwordViolateEnR {
        Core0PifPmsMonitorNonwordViolateEnR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - core_0_pif_pms_monitor_nonword_violate_clr"]
    #[inline(always)]
    pub fn core_0_pif_pms_monitor_nonword_violate_clr(
        &mut self,
    ) -> Core0PifPmsMonitorNonwordViolateClrW<'_, Core0PifPmsMonitor4Spec> {
        Core0PifPmsMonitorNonwordViolateClrW::new(self, 0)
    }
    #[doc = "Bit 1 - core_0_pif_pms_monitor_nonword_violate_en"]
    #[inline(always)]
    pub fn core_0_pif_pms_monitor_nonword_violate_en(
        &mut self,
    ) -> Core0PifPmsMonitorNonwordViolateEnW<'_, Core0PifPmsMonitor4Spec> {
        Core0PifPmsMonitorNonwordViolateEnW::new(self, 1)
    }
}
#[doc = "SENSITIVE_CORE_0_PIF_PMS_MONITOR_4_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_monitor_4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_pif_pms_monitor_4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0PifPmsMonitor4Spec;
impl crate::RegisterSpec for Core0PifPmsMonitor4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_0_pif_pms_monitor_4::R`](R) reader structure"]
impl crate::Readable for Core0PifPmsMonitor4Spec {}
#[doc = "`write(|w| ..)` method takes [`core_0_pif_pms_monitor_4::W`](W) writer structure"]
impl crate::Writable for Core0PifPmsMonitor4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CORE_0_PIF_PMS_MONITOR_4 to value 0x03"]
impl crate::Resettable for Core0PifPmsMonitor4Spec {
    const RESET_VALUE: u32 = 0x03;
}

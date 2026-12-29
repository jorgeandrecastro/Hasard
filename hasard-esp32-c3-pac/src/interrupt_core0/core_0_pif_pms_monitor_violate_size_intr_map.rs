#[doc = "Register `CORE_0_PIF_PMS_MONITOR_VIOLATE_SIZE_INTR_MAP` reader"]
pub type R = crate::R<Core0PifPmsMonitorViolateSizeIntrMapSpec>;
#[doc = "Register `CORE_0_PIF_PMS_MONITOR_VIOLATE_SIZE_INTR_MAP` writer"]
pub type W = crate::W<Core0PifPmsMonitorViolateSizeIntrMapSpec>;
#[doc = "Field `CORE_0_PIF_PMS_MONITOR_VIOLATE_SIZE_INTR_MAP` reader - reg_core0_core_0_pif_pms_monitor_violate_size_intr_map"]
pub type Core0PifPmsMonitorViolateSizeIntrMapR = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_MONITOR_VIOLATE_SIZE_INTR_MAP` writer - reg_core0_core_0_pif_pms_monitor_violate_size_intr_map"]
pub type Core0PifPmsMonitorViolateSizeIntrMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_core_0_pif_pms_monitor_violate_size_intr_map"]
    #[inline(always)]
    pub fn core_0_pif_pms_monitor_violate_size_intr_map(&self) -> Core0PifPmsMonitorViolateSizeIntrMapR {
        Core0PifPmsMonitorViolateSizeIntrMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_core_0_pif_pms_monitor_violate_size_intr_map"]
    #[inline(always)]
    pub fn core_0_pif_pms_monitor_violate_size_intr_map(
        &mut self,
    ) -> Core0PifPmsMonitorViolateSizeIntrMapW<'_, Core0PifPmsMonitorViolateSizeIntrMapSpec> {
        Core0PifPmsMonitorViolateSizeIntrMapW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_monitor_violate_size_intr_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_pif_pms_monitor_violate_size_intr_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0PifPmsMonitorViolateSizeIntrMapSpec;
impl crate::RegisterSpec for Core0PifPmsMonitorViolateSizeIntrMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_0_pif_pms_monitor_violate_size_intr_map::R`](R) reader structure"]
impl crate::Readable for Core0PifPmsMonitorViolateSizeIntrMapSpec {}
#[doc = "`write(|w| ..)` method takes [`core_0_pif_pms_monitor_violate_size_intr_map::W`](W) writer structure"]
impl crate::Writable for Core0PifPmsMonitorViolateSizeIntrMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CORE_0_PIF_PMS_MONITOR_VIOLATE_SIZE_INTR_MAP to value 0"]
impl crate::Resettable for Core0PifPmsMonitorViolateSizeIntrMapSpec {}

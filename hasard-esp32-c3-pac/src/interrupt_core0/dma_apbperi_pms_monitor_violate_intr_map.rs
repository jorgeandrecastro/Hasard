#[doc = "Register `DMA_APBPERI_PMS_MONITOR_VIOLATE_INTR_MAP` reader"]
pub type R = crate::R<DmaApbperiPmsMonitorViolateIntrMapSpec>;
#[doc = "Register `DMA_APBPERI_PMS_MONITOR_VIOLATE_INTR_MAP` writer"]
pub type W = crate::W<DmaApbperiPmsMonitorViolateIntrMapSpec>;
#[doc = "Field `DMA_APBPERI_PMS_MONITOR_VIOLATE_INTR_MAP` reader - reg_core0_dma_apbperi_pms_monitor_violate_intr_map"]
pub type DmaApbperiPmsMonitorViolateIntrMapR = crate::FieldReader;
#[doc = "Field `DMA_APBPERI_PMS_MONITOR_VIOLATE_INTR_MAP` writer - reg_core0_dma_apbperi_pms_monitor_violate_intr_map"]
pub type DmaApbperiPmsMonitorViolateIntrMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_dma_apbperi_pms_monitor_violate_intr_map"]
    #[inline(always)]
    pub fn dma_apbperi_pms_monitor_violate_intr_map(&self) -> DmaApbperiPmsMonitorViolateIntrMapR {
        DmaApbperiPmsMonitorViolateIntrMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_dma_apbperi_pms_monitor_violate_intr_map"]
    #[inline(always)]
    pub fn dma_apbperi_pms_monitor_violate_intr_map(
        &mut self,
    ) -> DmaApbperiPmsMonitorViolateIntrMapW<'_, DmaApbperiPmsMonitorViolateIntrMapSpec> {
        DmaApbperiPmsMonitorViolateIntrMapW::new(self, 0)
    }
}
#[doc = "dma pms violatile intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_pms_monitor_violate_intr_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_apbperi_pms_monitor_violate_intr_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaApbperiPmsMonitorViolateIntrMapSpec;
impl crate::RegisterSpec for DmaApbperiPmsMonitorViolateIntrMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_apbperi_pms_monitor_violate_intr_map::R`](R) reader structure"]
impl crate::Readable for DmaApbperiPmsMonitorViolateIntrMapSpec {}
#[doc = "`write(|w| ..)` method takes [`dma_apbperi_pms_monitor_violate_intr_map::W`](W) writer structure"]
impl crate::Writable for DmaApbperiPmsMonitorViolateIntrMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DMA_APBPERI_PMS_MONITOR_VIOLATE_INTR_MAP to value 0"]
impl crate::Resettable for DmaApbperiPmsMonitorViolateIntrMapSpec {}

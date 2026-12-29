#[doc = "Register `DMA_APBPERI_PMS_MONITOR_1` reader"]
pub type R = crate::R<DmaApbperiPmsMonitor1Spec>;
#[doc = "Register `DMA_APBPERI_PMS_MONITOR_1` writer"]
pub type W = crate::W<DmaApbperiPmsMonitor1Spec>;
#[doc = "Field `DMA_APBPERI_PMS_MONITOR_VIOLATE_CLR` reader - dma_apbperi_pms_monitor_violate_clr"]
pub type DmaApbperiPmsMonitorViolateClrR = crate::BitReader;
#[doc = "Field `DMA_APBPERI_PMS_MONITOR_VIOLATE_CLR` writer - dma_apbperi_pms_monitor_violate_clr"]
pub type DmaApbperiPmsMonitorViolateClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DMA_APBPERI_PMS_MONITOR_VIOLATE_EN` reader - dma_apbperi_pms_monitor_violate_en"]
pub type DmaApbperiPmsMonitorViolateEnR = crate::BitReader;
#[doc = "Field `DMA_APBPERI_PMS_MONITOR_VIOLATE_EN` writer - dma_apbperi_pms_monitor_violate_en"]
pub type DmaApbperiPmsMonitorViolateEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - dma_apbperi_pms_monitor_violate_clr"]
    #[inline(always)]
    pub fn dma_apbperi_pms_monitor_violate_clr(&self) -> DmaApbperiPmsMonitorViolateClrR {
        DmaApbperiPmsMonitorViolateClrR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - dma_apbperi_pms_monitor_violate_en"]
    #[inline(always)]
    pub fn dma_apbperi_pms_monitor_violate_en(&self) -> DmaApbperiPmsMonitorViolateEnR {
        DmaApbperiPmsMonitorViolateEnR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - dma_apbperi_pms_monitor_violate_clr"]
    #[inline(always)]
    pub fn dma_apbperi_pms_monitor_violate_clr(
        &mut self,
    ) -> DmaApbperiPmsMonitorViolateClrW<'_, DmaApbperiPmsMonitor1Spec> {
        DmaApbperiPmsMonitorViolateClrW::new(self, 0)
    }
    #[doc = "Bit 1 - dma_apbperi_pms_monitor_violate_en"]
    #[inline(always)]
    pub fn dma_apbperi_pms_monitor_violate_en(
        &mut self,
    ) -> DmaApbperiPmsMonitorViolateEnW<'_, DmaApbperiPmsMonitor1Spec> {
        DmaApbperiPmsMonitorViolateEnW::new(self, 1)
    }
}
#[doc = "SENSITIVE_DMA_APBPERI_PMS_MONITOR_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_pms_monitor_1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_apbperi_pms_monitor_1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaApbperiPmsMonitor1Spec;
impl crate::RegisterSpec for DmaApbperiPmsMonitor1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_apbperi_pms_monitor_1::R`](R) reader structure"]
impl crate::Readable for DmaApbperiPmsMonitor1Spec {}
#[doc = "`write(|w| ..)` method takes [`dma_apbperi_pms_monitor_1::W`](W) writer structure"]
impl crate::Writable for DmaApbperiPmsMonitor1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DMA_APBPERI_PMS_MONITOR_1 to value 0x03"]
impl crate::Resettable for DmaApbperiPmsMonitor1Spec {
    const RESET_VALUE: u32 = 0x03;
}

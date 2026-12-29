#[doc = "Register `DMA_APBPERI_PMS_MONITOR_0` reader"]
pub type R = crate::R<DmaApbperiPmsMonitor0Spec>;
#[doc = "Register `DMA_APBPERI_PMS_MONITOR_0` writer"]
pub type W = crate::W<DmaApbperiPmsMonitor0Spec>;
#[doc = "Field `DMA_APBPERI_PMS_MONITOR_LOCK` reader - dma_apbperi_pms_monitor_lock"]
pub type DmaApbperiPmsMonitorLockR = crate::BitReader;
#[doc = "Field `DMA_APBPERI_PMS_MONITOR_LOCK` writer - dma_apbperi_pms_monitor_lock"]
pub type DmaApbperiPmsMonitorLockW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - dma_apbperi_pms_monitor_lock"]
    #[inline(always)]
    pub fn dma_apbperi_pms_monitor_lock(&self) -> DmaApbperiPmsMonitorLockR {
        DmaApbperiPmsMonitorLockR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - dma_apbperi_pms_monitor_lock"]
    #[inline(always)]
    pub fn dma_apbperi_pms_monitor_lock(&mut self) -> DmaApbperiPmsMonitorLockW<'_, DmaApbperiPmsMonitor0Spec> {
        DmaApbperiPmsMonitorLockW::new(self, 0)
    }
}
#[doc = "SENSITIVE_DMA_APBPERI_PMS_MONITOR_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_pms_monitor_0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_apbperi_pms_monitor_0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaApbperiPmsMonitor0Spec;
impl crate::RegisterSpec for DmaApbperiPmsMonitor0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_apbperi_pms_monitor_0::R`](R) reader structure"]
impl crate::Readable for DmaApbperiPmsMonitor0Spec {}
#[doc = "`write(|w| ..)` method takes [`dma_apbperi_pms_monitor_0::W`](W) writer structure"]
impl crate::Writable for DmaApbperiPmsMonitor0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DMA_APBPERI_PMS_MONITOR_0 to value 0"]
impl crate::Resettable for DmaApbperiPmsMonitor0Spec {}

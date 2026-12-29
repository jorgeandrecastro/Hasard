#[doc = "Register `DMA_APBPERI_PMS_MONITOR_2` reader"]
pub type R = crate::R<DmaApbperiPmsMonitor2Spec>;
#[doc = "Field `DMA_APBPERI_PMS_MONITOR_VIOLATE_INTR` reader - dma_apbperi_pms_monitor_violate_intr"]
pub type DmaApbperiPmsMonitorViolateIntrR = crate::BitReader;
#[doc = "Field `DMA_APBPERI_PMS_MONITOR_VIOLATE_STATUS_WORLD` reader - dma_apbperi_pms_monitor_violate_status_world"]
pub type DmaApbperiPmsMonitorViolateStatusWorldR = crate::FieldReader;
#[doc = "Field `DMA_APBPERI_PMS_MONITOR_VIOLATE_STATUS_ADDR` reader - dma_apbperi_pms_monitor_violate_status_addr"]
pub type DmaApbperiPmsMonitorViolateStatusAddrR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bit 0 - dma_apbperi_pms_monitor_violate_intr"]
    #[inline(always)]
    pub fn dma_apbperi_pms_monitor_violate_intr(&self) -> DmaApbperiPmsMonitorViolateIntrR {
        DmaApbperiPmsMonitorViolateIntrR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2 - dma_apbperi_pms_monitor_violate_status_world"]
    #[inline(always)]
    pub fn dma_apbperi_pms_monitor_violate_status_world(&self) -> DmaApbperiPmsMonitorViolateStatusWorldR {
        DmaApbperiPmsMonitorViolateStatusWorldR::new(((self.bits >> 1) & 3) as u8)
    }
    #[doc = "Bits 3:26 - dma_apbperi_pms_monitor_violate_status_addr"]
    #[inline(always)]
    pub fn dma_apbperi_pms_monitor_violate_status_addr(&self) -> DmaApbperiPmsMonitorViolateStatusAddrR {
        DmaApbperiPmsMonitorViolateStatusAddrR::new((self.bits >> 3) & 0x00ff_ffff)
    }
}
#[doc = "SENSITIVE_DMA_APBPERI_PMS_MONITOR_2_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_pms_monitor_2::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaApbperiPmsMonitor2Spec;
impl crate::RegisterSpec for DmaApbperiPmsMonitor2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_apbperi_pms_monitor_2::R`](R) reader structure"]
impl crate::Readable for DmaApbperiPmsMonitor2Spec {}
#[doc = "`reset()` method sets DMA_APBPERI_PMS_MONITOR_2 to value 0"]
impl crate::Resettable for DmaApbperiPmsMonitor2Spec {}

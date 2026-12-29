#[doc = "Register `DMA_APBPERI_PMS_MONITOR_3` reader"]
pub type R = crate::R<DmaApbperiPmsMonitor3Spec>;
#[doc = "Field `DMA_APBPERI_PMS_MONITOR_VIOLATE_STATUS_WR` reader - dma_apbperi_pms_monitor_violate_status_wr"]
pub type DmaApbperiPmsMonitorViolateStatusWrR = crate::BitReader;
#[doc = "Field `DMA_APBPERI_PMS_MONITOR_VIOLATE_STATUS_BYTEEN` reader - dma_apbperi_pms_monitor_violate_status_byteen"]
pub type DmaApbperiPmsMonitorViolateStatusByteenR = crate::FieldReader;
impl R {
    #[doc = "Bit 0 - dma_apbperi_pms_monitor_violate_status_wr"]
    #[inline(always)]
    pub fn dma_apbperi_pms_monitor_violate_status_wr(&self) -> DmaApbperiPmsMonitorViolateStatusWrR {
        DmaApbperiPmsMonitorViolateStatusWrR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:4 - dma_apbperi_pms_monitor_violate_status_byteen"]
    #[inline(always)]
    pub fn dma_apbperi_pms_monitor_violate_status_byteen(&self) -> DmaApbperiPmsMonitorViolateStatusByteenR {
        DmaApbperiPmsMonitorViolateStatusByteenR::new(((self.bits >> 1) & 0x0f) as u8)
    }
}
#[doc = "SENSITIVE_DMA_APBPERI_PMS_MONITOR_3_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_pms_monitor_3::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaApbperiPmsMonitor3Spec;
impl crate::RegisterSpec for DmaApbperiPmsMonitor3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_apbperi_pms_monitor_3::R`](R) reader structure"]
impl crate::Readable for DmaApbperiPmsMonitor3Spec {}
#[doc = "`reset()` method sets DMA_APBPERI_PMS_MONITOR_3 to value 0"]
impl crate::Resettable for DmaApbperiPmsMonitor3Spec {}

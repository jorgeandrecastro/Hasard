#[doc = "Register `CORE_0_DRAM0_EXCEPTION_MONITOR_0` reader"]
pub type R = crate::R<Core0Dram0ExceptionMonitor0Spec>;
#[doc = "Field `CORE_0_DRAM0_RECORDING_ADDR_0` reader - reg_core_0_dram0_recording_addr_0"]
pub type Core0Dram0RecordingAddr0R = crate::FieldReader<u32>;
#[doc = "Field `CORE_0_DRAM0_RECORDING_WR_0` reader - reg_core_0_dram0_recording_wr_0"]
pub type Core0Dram0RecordingWr0R = crate::BitReader;
#[doc = "Field `CORE_0_DRAM0_RECORDING_BYTEEN_0` reader - reg_core_0_dram0_recording_byteen_0"]
pub type Core0Dram0RecordingByteen0R = crate::FieldReader;
impl R {
    #[doc = "Bits 0:23 - reg_core_0_dram0_recording_addr_0"]
    #[inline(always)]
    pub fn core_0_dram0_recording_addr_0(&self) -> Core0Dram0RecordingAddr0R {
        Core0Dram0RecordingAddr0R::new(self.bits & 0x00ff_ffff)
    }
    #[doc = "Bit 24 - reg_core_0_dram0_recording_wr_0"]
    #[inline(always)]
    pub fn core_0_dram0_recording_wr_0(&self) -> Core0Dram0RecordingWr0R {
        Core0Dram0RecordingWr0R::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bits 25:28 - reg_core_0_dram0_recording_byteen_0"]
    #[inline(always)]
    pub fn core_0_dram0_recording_byteen_0(&self) -> Core0Dram0RecordingByteen0R {
        Core0Dram0RecordingByteen0R::new(((self.bits >> 25) & 0x0f) as u8)
    }
}
#[doc = "ASSIST_DEBUG_CORE_0_DRAM0_EXCEPTION_MONITOR_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_dram0_exception_monitor_0::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0Dram0ExceptionMonitor0Spec;
impl crate::RegisterSpec for Core0Dram0ExceptionMonitor0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_0_dram0_exception_monitor_0::R`](R) reader structure"]
impl crate::Readable for Core0Dram0ExceptionMonitor0Spec {}
#[doc = "`reset()` method sets CORE_0_DRAM0_EXCEPTION_MONITOR_0 to value 0"]
impl crate::Resettable for Core0Dram0ExceptionMonitor0Spec {}

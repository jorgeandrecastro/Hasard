#[doc = "Register `CORE_0_DRAM0_EXCEPTION_MONITOR_3` reader"]
pub type R = crate::R<Core0Dram0ExceptionMonitor3Spec>;
#[doc = "Field `CORE_0_DRAM0_RECORDING_PC_1` reader - reg_core_0_dram0_recording_pc_1"]
pub type Core0Dram0RecordingPc1R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - reg_core_0_dram0_recording_pc_1"]
    #[inline(always)]
    pub fn core_0_dram0_recording_pc_1(&self) -> Core0Dram0RecordingPc1R {
        Core0Dram0RecordingPc1R::new(self.bits)
    }
}
#[doc = "ASSIST_DEBUG_CORE_0_DRAM0_EXCEPTION_MONITOR_3_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_dram0_exception_monitor_3::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0Dram0ExceptionMonitor3Spec;
impl crate::RegisterSpec for Core0Dram0ExceptionMonitor3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_0_dram0_exception_monitor_3::R`](R) reader structure"]
impl crate::Readable for Core0Dram0ExceptionMonitor3Spec {}
#[doc = "`reset()` method sets CORE_0_DRAM0_EXCEPTION_MONITOR_3 to value 0"]
impl crate::Resettable for Core0Dram0ExceptionMonitor3Spec {}

#[doc = "Register `C0RE_0_DEBUG_MODE` reader"]
pub type R = crate::R<C0re0DebugModeSpec>;
#[doc = "Field `CORE_0_DEBUG_MODE` reader - reg_core_0_debug_mode"]
pub type Core0DebugModeR = crate::BitReader;
#[doc = "Field `CORE_0_DEBUG_MODULE_ACTIVE` reader - reg_core_0_debug_module_active"]
pub type Core0DebugModuleActiveR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - reg_core_0_debug_mode"]
    #[inline(always)]
    pub fn core_0_debug_mode(&self) -> Core0DebugModeR {
        Core0DebugModeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - reg_core_0_debug_module_active"]
    #[inline(always)]
    pub fn core_0_debug_module_active(&self) -> Core0DebugModuleActiveR {
        Core0DebugModuleActiveR::new(((self.bits >> 1) & 1) != 0)
    }
}
#[doc = "ASSIST_DEBUG_C0RE_0_DEBUG_MODE\n\nYou can [`read`](crate::Reg::read) this register and get [`c0re_0_debug_mode::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct C0re0DebugModeSpec;
impl crate::RegisterSpec for C0re0DebugModeSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`c0re_0_debug_mode::R`](R) reader structure"]
impl crate::Readable for C0re0DebugModeSpec {}
#[doc = "`reset()` method sets C0RE_0_DEBUG_MODE to value 0"]
impl crate::Resettable for C0re0DebugModeSpec {}

#[doc = "Register `INTERNAL_SRAM_USAGE_4` reader"]
pub type R = crate::R<InternalSramUsage4Spec>;
#[doc = "Register `INTERNAL_SRAM_USAGE_4` writer"]
pub type W = crate::W<InternalSramUsage4Spec>;
#[doc = "Field `INTERNAL_SRAM_USAGE_LOG_SRAM` reader - internal_sram_usage_log_sram"]
pub type InternalSramUsageLogSramR = crate::BitReader;
#[doc = "Field `INTERNAL_SRAM_USAGE_LOG_SRAM` writer - internal_sram_usage_log_sram"]
pub type InternalSramUsageLogSramW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - internal_sram_usage_log_sram"]
    #[inline(always)]
    pub fn internal_sram_usage_log_sram(&self) -> InternalSramUsageLogSramR {
        InternalSramUsageLogSramR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - internal_sram_usage_log_sram"]
    #[inline(always)]
    pub fn internal_sram_usage_log_sram(&mut self) -> InternalSramUsageLogSramW<'_, InternalSramUsage4Spec> {
        InternalSramUsageLogSramW::new(self, 0)
    }
}
#[doc = "SENSITIVE_INTERNAL_SRAM_USAGE_4_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`internal_sram_usage_4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`internal_sram_usage_4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InternalSramUsage4Spec;
impl crate::RegisterSpec for InternalSramUsage4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`internal_sram_usage_4::R`](R) reader structure"]
impl crate::Readable for InternalSramUsage4Spec {}
#[doc = "`write(|w| ..)` method takes [`internal_sram_usage_4::W`](W) writer structure"]
impl crate::Writable for InternalSramUsage4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets INTERNAL_SRAM_USAGE_4 to value 0"]
impl crate::Resettable for InternalSramUsage4Spec {}

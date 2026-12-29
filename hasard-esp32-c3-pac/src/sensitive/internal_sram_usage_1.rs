#[doc = "Register `INTERNAL_SRAM_USAGE_1` reader"]
pub type R = crate::R<InternalSramUsage1Spec>;
#[doc = "Register `INTERNAL_SRAM_USAGE_1` writer"]
pub type W = crate::W<InternalSramUsage1Spec>;
#[doc = "Field `INTERNAL_SRAM_USAGE_CPU_CACHE` reader - internal_sram_usage_cpu_cache"]
pub type InternalSramUsageCpuCacheR = crate::BitReader;
#[doc = "Field `INTERNAL_SRAM_USAGE_CPU_CACHE` writer - internal_sram_usage_cpu_cache"]
pub type InternalSramUsageCpuCacheW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `INTERNAL_SRAM_USAGE_CPU_SRAM` reader - internal_sram_usage_cpu_sram"]
pub type InternalSramUsageCpuSramR = crate::FieldReader;
#[doc = "Field `INTERNAL_SRAM_USAGE_CPU_SRAM` writer - internal_sram_usage_cpu_sram"]
pub type InternalSramUsageCpuSramW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
impl R {
    #[doc = "Bit 0 - internal_sram_usage_cpu_cache"]
    #[inline(always)]
    pub fn internal_sram_usage_cpu_cache(&self) -> InternalSramUsageCpuCacheR {
        InternalSramUsageCpuCacheR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:3 - internal_sram_usage_cpu_sram"]
    #[inline(always)]
    pub fn internal_sram_usage_cpu_sram(&self) -> InternalSramUsageCpuSramR {
        InternalSramUsageCpuSramR::new(((self.bits >> 1) & 7) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - internal_sram_usage_cpu_cache"]
    #[inline(always)]
    pub fn internal_sram_usage_cpu_cache(&mut self) -> InternalSramUsageCpuCacheW<'_, InternalSramUsage1Spec> {
        InternalSramUsageCpuCacheW::new(self, 0)
    }
    #[doc = "Bits 1:3 - internal_sram_usage_cpu_sram"]
    #[inline(always)]
    pub fn internal_sram_usage_cpu_sram(&mut self) -> InternalSramUsageCpuSramW<'_, InternalSramUsage1Spec> {
        InternalSramUsageCpuSramW::new(self, 1)
    }
}
#[doc = "SENSITIVE_INTERNAL_SRAM_USAGE_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`internal_sram_usage_1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`internal_sram_usage_1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InternalSramUsage1Spec;
impl crate::RegisterSpec for InternalSramUsage1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`internal_sram_usage_1::R`](R) reader structure"]
impl crate::Readable for InternalSramUsage1Spec {}
#[doc = "`write(|w| ..)` method takes [`internal_sram_usage_1::W`](W) writer structure"]
impl crate::Writable for InternalSramUsage1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets INTERNAL_SRAM_USAGE_1 to value 0x0f"]
impl crate::Resettable for InternalSramUsage1Spec {
    const RESET_VALUE: u32 = 0x0f;
}

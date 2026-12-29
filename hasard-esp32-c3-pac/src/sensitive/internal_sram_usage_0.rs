#[doc = "Register `INTERNAL_SRAM_USAGE_0` reader"]
pub type R = crate::R<InternalSramUsage0Spec>;
#[doc = "Register `INTERNAL_SRAM_USAGE_0` writer"]
pub type W = crate::W<InternalSramUsage0Spec>;
#[doc = "Field `INTERNAL_SRAM_USAGE_LOCK` reader - internal_sram_usage_lock"]
pub type InternalSramUsageLockR = crate::BitReader;
#[doc = "Field `INTERNAL_SRAM_USAGE_LOCK` writer - internal_sram_usage_lock"]
pub type InternalSramUsageLockW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - internal_sram_usage_lock"]
    #[inline(always)]
    pub fn internal_sram_usage_lock(&self) -> InternalSramUsageLockR {
        InternalSramUsageLockR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - internal_sram_usage_lock"]
    #[inline(always)]
    pub fn internal_sram_usage_lock(&mut self) -> InternalSramUsageLockW<'_, InternalSramUsage0Spec> {
        InternalSramUsageLockW::new(self, 0)
    }
}
#[doc = "SENSITIVE_INTERNAL_SRAM_USAGE_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`internal_sram_usage_0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`internal_sram_usage_0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InternalSramUsage0Spec;
impl crate::RegisterSpec for InternalSramUsage0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`internal_sram_usage_0::R`](R) reader structure"]
impl crate::Readable for InternalSramUsage0Spec {}
#[doc = "`write(|w| ..)` method takes [`internal_sram_usage_0::W`](W) writer structure"]
impl crate::Writable for InternalSramUsage0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets INTERNAL_SRAM_USAGE_0 to value 0"]
impl crate::Resettable for InternalSramUsage0Spec {}

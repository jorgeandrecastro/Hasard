#[doc = "Register `INTERNAL_SRAM_USAGE_3` reader"]
pub type R = crate::R<InternalSramUsage3Spec>;
#[doc = "Register `INTERNAL_SRAM_USAGE_3` writer"]
pub type W = crate::W<InternalSramUsage3Spec>;
#[doc = "Field `INTERNAL_SRAM_USAGE_MAC_DUMP_SRAM` reader - internal_sram_usage_mac_dump_sram"]
pub type InternalSramUsageMacDumpSramR = crate::FieldReader;
#[doc = "Field `INTERNAL_SRAM_USAGE_MAC_DUMP_SRAM` writer - internal_sram_usage_mac_dump_sram"]
pub type InternalSramUsageMacDumpSramW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `INTERNAL_SRAM_ALLOC_MAC_DUMP` reader - internal_sram_alloc_mac_dump"]
pub type InternalSramAllocMacDumpR = crate::BitReader;
#[doc = "Field `INTERNAL_SRAM_ALLOC_MAC_DUMP` writer - internal_sram_alloc_mac_dump"]
pub type InternalSramAllocMacDumpW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:2 - internal_sram_usage_mac_dump_sram"]
    #[inline(always)]
    pub fn internal_sram_usage_mac_dump_sram(&self) -> InternalSramUsageMacDumpSramR {
        InternalSramUsageMacDumpSramR::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3 - internal_sram_alloc_mac_dump"]
    #[inline(always)]
    pub fn internal_sram_alloc_mac_dump(&self) -> InternalSramAllocMacDumpR {
        InternalSramAllocMacDumpR::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:2 - internal_sram_usage_mac_dump_sram"]
    #[inline(always)]
    pub fn internal_sram_usage_mac_dump_sram(&mut self) -> InternalSramUsageMacDumpSramW<'_, InternalSramUsage3Spec> {
        InternalSramUsageMacDumpSramW::new(self, 0)
    }
    #[doc = "Bit 3 - internal_sram_alloc_mac_dump"]
    #[inline(always)]
    pub fn internal_sram_alloc_mac_dump(&mut self) -> InternalSramAllocMacDumpW<'_, InternalSramUsage3Spec> {
        InternalSramAllocMacDumpW::new(self, 3)
    }
}
#[doc = "SENSITIVE_INTERNAL_SRAM_USAGE_3_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`internal_sram_usage_3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`internal_sram_usage_3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InternalSramUsage3Spec;
impl crate::RegisterSpec for InternalSramUsage3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`internal_sram_usage_3::R`](R) reader structure"]
impl crate::Readable for InternalSramUsage3Spec {}
#[doc = "`write(|w| ..)` method takes [`internal_sram_usage_3::W`](W) writer structure"]
impl crate::Writable for InternalSramUsage3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets INTERNAL_SRAM_USAGE_3 to value 0"]
impl crate::Resettable for InternalSramUsage3Spec {}

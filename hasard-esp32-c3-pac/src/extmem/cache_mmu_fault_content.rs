#[doc = "Register `CACHE_MMU_FAULT_CONTENT` reader"]
pub type R = crate::R<CacheMmuFaultContentSpec>;
#[doc = "Field `CACHE_MMU_FAULT_CONTENT` reader - The bits are used to indicate the content of mmu entry which cause mmu fault.."]
pub type CacheMmuFaultContentR = crate::FieldReader<u16>;
#[doc = "Field `CACHE_MMU_FAULT_CODE` reader - The right-most 3 bits are used to indicate the operations which cause mmu fault occurrence. 0: default, 1: cpu miss, 2: preload miss, 3: writeback, 4: cpu miss evict recovery address, 5: load miss evict recovery address, 6: external dma tx, 7: external dma rx. The most significant bit is used to indicate this operation occurs in which one icache."]
pub type CacheMmuFaultCodeR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:9 - The bits are used to indicate the content of mmu entry which cause mmu fault.."]
    #[inline(always)]
    pub fn cache_mmu_fault_content(&self) -> CacheMmuFaultContentR {
        CacheMmuFaultContentR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 10:13 - The right-most 3 bits are used to indicate the operations which cause mmu fault occurrence. 0: default, 1: cpu miss, 2: preload miss, 3: writeback, 4: cpu miss evict recovery address, 5: load miss evict recovery address, 6: external dma tx, 7: external dma rx. The most significant bit is used to indicate this operation occurs in which one icache."]
    #[inline(always)]
    pub fn cache_mmu_fault_code(&self) -> CacheMmuFaultCodeR {
        CacheMmuFaultCodeR::new(((self.bits >> 10) & 0x0f) as u8)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_mmu_fault_content::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CacheMmuFaultContentSpec;
impl crate::RegisterSpec for CacheMmuFaultContentSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cache_mmu_fault_content::R`](R) reader structure"]
impl crate::Readable for CacheMmuFaultContentSpec {}
#[doc = "`reset()` method sets CACHE_MMU_FAULT_CONTENT to value 0"]
impl crate::Resettable for CacheMmuFaultContentSpec {}

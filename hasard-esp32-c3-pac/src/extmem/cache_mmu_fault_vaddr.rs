#[doc = "Register `CACHE_MMU_FAULT_VADDR` reader"]
pub type R = crate::R<CacheMmuFaultVaddrSpec>;
#[doc = "Field `CACHE_MMU_FAULT_VADDR` reader - The bits are used to indicate the virtual address which cause mmu fault.."]
pub type CacheMmuFaultVaddrR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - The bits are used to indicate the virtual address which cause mmu fault.."]
    #[inline(always)]
    pub fn cache_mmu_fault_vaddr(&self) -> CacheMmuFaultVaddrR {
        CacheMmuFaultVaddrR::new(self.bits)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_mmu_fault_vaddr::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CacheMmuFaultVaddrSpec;
impl crate::RegisterSpec for CacheMmuFaultVaddrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cache_mmu_fault_vaddr::R`](R) reader structure"]
impl crate::Readable for CacheMmuFaultVaddrSpec {}
#[doc = "`reset()` method sets CACHE_MMU_FAULT_VADDR to value 0"]
impl crate::Resettable for CacheMmuFaultVaddrSpec {}

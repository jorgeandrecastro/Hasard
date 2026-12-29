#[doc = "Register `CACHE_MMU_OWNER` reader"]
pub type R = crate::R<CacheMmuOwnerSpec>;
#[doc = "Register `CACHE_MMU_OWNER` writer"]
pub type W = crate::W<CacheMmuOwnerSpec>;
#[doc = "Field `CACHE_MMU_OWNER` reader - The bits are used to specify the owner of MMU.bit0/bit2: ibus, bit1/bit3: dbus"]
pub type CacheMmuOwnerR = crate::FieldReader;
#[doc = "Field `CACHE_MMU_OWNER` writer - The bits are used to specify the owner of MMU.bit0/bit2: ibus, bit1/bit3: dbus"]
pub type CacheMmuOwnerW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - The bits are used to specify the owner of MMU.bit0/bit2: ibus, bit1/bit3: dbus"]
    #[inline(always)]
    pub fn cache_mmu_owner(&self) -> CacheMmuOwnerR {
        CacheMmuOwnerR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - The bits are used to specify the owner of MMU.bit0/bit2: ibus, bit1/bit3: dbus"]
    #[inline(always)]
    pub fn cache_mmu_owner(&mut self) -> CacheMmuOwnerW<'_, CacheMmuOwnerSpec> {
        CacheMmuOwnerW::new(self, 0)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_mmu_owner::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_mmu_owner::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CacheMmuOwnerSpec;
impl crate::RegisterSpec for CacheMmuOwnerSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cache_mmu_owner::R`](R) reader structure"]
impl crate::Readable for CacheMmuOwnerSpec {}
#[doc = "`write(|w| ..)` method takes [`cache_mmu_owner::W`](W) writer structure"]
impl crate::Writable for CacheMmuOwnerSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CACHE_MMU_OWNER to value 0"]
impl crate::Resettable for CacheMmuOwnerSpec {}

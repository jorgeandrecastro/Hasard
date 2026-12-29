#[doc = "Register `PHYSICAL_ADDRESS` reader"]
pub type R = crate::R<PhysicalAddressSpec>;
#[doc = "Register `PHYSICAL_ADDRESS` writer"]
pub type W = crate::W<PhysicalAddressSpec>;
#[doc = "Field `PHYSICAL_ADDRESS` reader - Those bits stores the physical address. If linesize is 16-byte, the physical address should be aligned of 16 bytes. If linesize is 32-byte, the physical address should be aligned of 32 bytes."]
pub type PhysicalAddressR = crate::FieldReader<u32>;
#[doc = "Field `PHYSICAL_ADDRESS` writer - Those bits stores the physical address. If linesize is 16-byte, the physical address should be aligned of 16 bytes. If linesize is 32-byte, the physical address should be aligned of 32 bytes."]
pub type PhysicalAddressW<'a, REG> = crate::FieldWriter<'a, REG, 30, u32>;
impl R {
    #[doc = "Bits 0:29 - Those bits stores the physical address. If linesize is 16-byte, the physical address should be aligned of 16 bytes. If linesize is 32-byte, the physical address should be aligned of 32 bytes."]
    #[inline(always)]
    pub fn physical_address(&self) -> PhysicalAddressR {
        PhysicalAddressR::new(self.bits & 0x3fff_ffff)
    }
}
impl W {
    #[doc = "Bits 0:29 - Those bits stores the physical address. If linesize is 16-byte, the physical address should be aligned of 16 bytes. If linesize is 32-byte, the physical address should be aligned of 32 bytes."]
    #[inline(always)]
    pub fn physical_address(&mut self) -> PhysicalAddressW<'_, PhysicalAddressSpec> {
        PhysicalAddressW::new(self, 0)
    }
}
#[doc = "XTS-AES physical address register\n\nYou can [`read`](crate::Reg::read) this register and get [`physical_address::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`physical_address::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PhysicalAddressSpec;
impl crate::RegisterSpec for PhysicalAddressSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`physical_address::R`](R) reader structure"]
impl crate::Readable for PhysicalAddressSpec {}
#[doc = "`write(|w| ..)` method takes [`physical_address::W`](W) writer structure"]
impl crate::Writable for PhysicalAddressSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PHYSICAL_ADDRESS to value 0"]
impl crate::Resettable for PhysicalAddressSpec {}

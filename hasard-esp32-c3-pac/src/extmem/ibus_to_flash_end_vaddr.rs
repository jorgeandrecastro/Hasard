#[doc = "Register `IBUS_TO_FLASH_END_VADDR` reader"]
pub type R = crate::R<IbusToFlashEndVaddrSpec>;
#[doc = "Register `IBUS_TO_FLASH_END_VADDR` writer"]
pub type W = crate::W<IbusToFlashEndVaddrSpec>;
#[doc = "Field `IBUS_TO_FLASH_END_VADDR` reader - The bits are used to configure the end virtual address of ibus to access flash. The register is used to give constraints to ibus access counter."]
pub type IbusToFlashEndVaddrR = crate::FieldReader<u32>;
#[doc = "Field `IBUS_TO_FLASH_END_VADDR` writer - The bits are used to configure the end virtual address of ibus to access flash. The register is used to give constraints to ibus access counter."]
pub type IbusToFlashEndVaddrW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - The bits are used to configure the end virtual address of ibus to access flash. The register is used to give constraints to ibus access counter."]
    #[inline(always)]
    pub fn ibus_to_flash_end_vaddr(&self) -> IbusToFlashEndVaddrR {
        IbusToFlashEndVaddrR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - The bits are used to configure the end virtual address of ibus to access flash. The register is used to give constraints to ibus access counter."]
    #[inline(always)]
    pub fn ibus_to_flash_end_vaddr(&mut self) -> IbusToFlashEndVaddrW<'_, IbusToFlashEndVaddrSpec> {
        IbusToFlashEndVaddrW::new(self, 0)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`ibus_to_flash_end_vaddr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ibus_to_flash_end_vaddr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IbusToFlashEndVaddrSpec;
impl crate::RegisterSpec for IbusToFlashEndVaddrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ibus_to_flash_end_vaddr::R`](R) reader structure"]
impl crate::Readable for IbusToFlashEndVaddrSpec {}
#[doc = "`write(|w| ..)` method takes [`ibus_to_flash_end_vaddr::W`](W) writer structure"]
impl crate::Writable for IbusToFlashEndVaddrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets IBUS_TO_FLASH_END_VADDR to value 0x427f_ffff"]
impl crate::Resettable for IbusToFlashEndVaddrSpec {
    const RESET_VALUE: u32 = 0x427f_ffff;
}

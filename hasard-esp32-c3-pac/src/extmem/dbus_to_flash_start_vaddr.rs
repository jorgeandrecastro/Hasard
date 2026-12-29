#[doc = "Register `DBUS_TO_FLASH_START_VADDR` reader"]
pub type R = crate::R<DbusToFlashStartVaddrSpec>;
#[doc = "Register `DBUS_TO_FLASH_START_VADDR` writer"]
pub type W = crate::W<DbusToFlashStartVaddrSpec>;
#[doc = "Field `DBUS_TO_FLASH_START_VADDR` reader - The bits are used to configure the start virtual address of dbus to access flash. The register is used to give constraints to dbus access counter."]
pub type DbusToFlashStartVaddrR = crate::FieldReader<u32>;
#[doc = "Field `DBUS_TO_FLASH_START_VADDR` writer - The bits are used to configure the start virtual address of dbus to access flash. The register is used to give constraints to dbus access counter."]
pub type DbusToFlashStartVaddrW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - The bits are used to configure the start virtual address of dbus to access flash. The register is used to give constraints to dbus access counter."]
    #[inline(always)]
    pub fn dbus_to_flash_start_vaddr(&self) -> DbusToFlashStartVaddrR {
        DbusToFlashStartVaddrR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - The bits are used to configure the start virtual address of dbus to access flash. The register is used to give constraints to dbus access counter."]
    #[inline(always)]
    pub fn dbus_to_flash_start_vaddr(&mut self) -> DbusToFlashStartVaddrW<'_, DbusToFlashStartVaddrSpec> {
        DbusToFlashStartVaddrW::new(self, 0)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`dbus_to_flash_start_vaddr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dbus_to_flash_start_vaddr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DbusToFlashStartVaddrSpec;
impl crate::RegisterSpec for DbusToFlashStartVaddrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dbus_to_flash_start_vaddr::R`](R) reader structure"]
impl crate::Readable for DbusToFlashStartVaddrSpec {}
#[doc = "`write(|w| ..)` method takes [`dbus_to_flash_start_vaddr::W`](W) writer structure"]
impl crate::Writable for DbusToFlashStartVaddrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DBUS_TO_FLASH_START_VADDR to value 0x3c00_0000"]
impl crate::Resettable for DbusToFlashStartVaddrSpec {
    const RESET_VALUE: u32 = 0x3c00_0000;
}

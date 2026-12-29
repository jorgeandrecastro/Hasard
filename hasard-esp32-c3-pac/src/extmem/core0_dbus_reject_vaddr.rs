#[doc = "Register `CORE0_DBUS_REJECT_VADDR` reader"]
pub type R = crate::R<Core0DbusRejectVaddrSpec>;
#[doc = "Field `CORE0_DBUS_VADDR` reader - The bits are used to indicate the virtual address of CPU access dbus when authentication fail."]
pub type Core0DbusVaddrR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - The bits are used to indicate the virtual address of CPU access dbus when authentication fail."]
    #[inline(always)]
    pub fn core0_dbus_vaddr(&self) -> Core0DbusVaddrR {
        Core0DbusVaddrR::new(self.bits)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`core0_dbus_reject_vaddr::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0DbusRejectVaddrSpec;
impl crate::RegisterSpec for Core0DbusRejectVaddrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core0_dbus_reject_vaddr::R`](R) reader structure"]
impl crate::Readable for Core0DbusRejectVaddrSpec {}
#[doc = "`reset()` method sets CORE0_DBUS_REJECT_VADDR to value 0xffff_ffff"]
impl crate::Resettable for Core0DbusRejectVaddrSpec {
    const RESET_VALUE: u32 = 0xffff_ffff;
}

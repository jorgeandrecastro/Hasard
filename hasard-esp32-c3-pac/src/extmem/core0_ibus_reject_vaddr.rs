#[doc = "Register `CORE0_IBUS_REJECT_VADDR` reader"]
pub type R = crate::R<Core0IbusRejectVaddrSpec>;
#[doc = "Field `CORE0_IBUS_VADDR` reader - The bits are used to indicate the virtual address of CPU access ibus when authentication fail."]
pub type Core0IbusVaddrR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - The bits are used to indicate the virtual address of CPU access ibus when authentication fail."]
    #[inline(always)]
    pub fn core0_ibus_vaddr(&self) -> Core0IbusVaddrR {
        Core0IbusVaddrR::new(self.bits)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`core0_ibus_reject_vaddr::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0IbusRejectVaddrSpec;
impl crate::RegisterSpec for Core0IbusRejectVaddrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core0_ibus_reject_vaddr::R`](R) reader structure"]
impl crate::Readable for Core0IbusRejectVaddrSpec {}
#[doc = "`reset()` method sets CORE0_IBUS_REJECT_VADDR to value 0xffff_ffff"]
impl crate::Resettable for Core0IbusRejectVaddrSpec {
    const RESET_VALUE: u32 = 0xffff_ffff;
}

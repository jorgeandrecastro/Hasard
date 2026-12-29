#[doc = "Register `CORE0_IBUS_REJECT_ST` reader"]
pub type R = crate::R<Core0IbusRejectStSpec>;
#[doc = "Field `CORE0_IBUS_ATTR` reader - The bits are used to indicate the attribute of CPU access ibus when authentication fail. 0: invalidate, 1: execute-able, 2: read-able"]
pub type Core0IbusAttrR = crate::FieldReader;
#[doc = "Field `CORE0_IBUS_WORLD` reader - The bit is used to indicate the world of CPU access ibus when authentication fail. 0: WORLD0, 1: WORLD1"]
pub type Core0IbusWorldR = crate::BitReader;
impl R {
    #[doc = "Bits 0:2 - The bits are used to indicate the attribute of CPU access ibus when authentication fail. 0: invalidate, 1: execute-able, 2: read-able"]
    #[inline(always)]
    pub fn core0_ibus_attr(&self) -> Core0IbusAttrR {
        Core0IbusAttrR::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3 - The bit is used to indicate the world of CPU access ibus when authentication fail. 0: WORLD0, 1: WORLD1"]
    #[inline(always)]
    pub fn core0_ibus_world(&self) -> Core0IbusWorldR {
        Core0IbusWorldR::new(((self.bits >> 3) & 1) != 0)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`core0_ibus_reject_st::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0IbusRejectStSpec;
impl crate::RegisterSpec for Core0IbusRejectStSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core0_ibus_reject_st::R`](R) reader structure"]
impl crate::Readable for Core0IbusRejectStSpec {}
#[doc = "`reset()` method sets CORE0_IBUS_REJECT_ST to value 0"]
impl crate::Resettable for Core0IbusRejectStSpec {}

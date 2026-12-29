#[doc = "Register `CORE0_DBUS_REJECT_ST` reader"]
pub type R = crate::R<Core0DbusRejectStSpec>;
#[doc = "Field `CORE0_DBUS_ATTR` reader - The bits are used to indicate the attribute of CPU access dbus when authentication fail. 0: invalidate, 1: execute-able, 2: read-able, 4: write-able."]
pub type Core0DbusAttrR = crate::FieldReader;
#[doc = "Field `CORE0_DBUS_WORLD` reader - The bit is used to indicate the world of CPU access dbus when authentication fail. 0: WORLD0, 1: WORLD1"]
pub type Core0DbusWorldR = crate::BitReader;
impl R {
    #[doc = "Bits 0:2 - The bits are used to indicate the attribute of CPU access dbus when authentication fail. 0: invalidate, 1: execute-able, 2: read-able, 4: write-able."]
    #[inline(always)]
    pub fn core0_dbus_attr(&self) -> Core0DbusAttrR {
        Core0DbusAttrR::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3 - The bit is used to indicate the world of CPU access dbus when authentication fail. 0: WORLD0, 1: WORLD1"]
    #[inline(always)]
    pub fn core0_dbus_world(&self) -> Core0DbusWorldR {
        Core0DbusWorldR::new(((self.bits >> 3) & 1) != 0)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`core0_dbus_reject_st::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0DbusRejectStSpec;
impl crate::RegisterSpec for Core0DbusRejectStSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core0_dbus_reject_st::R`](R) reader structure"]
impl crate::Readable for Core0DbusRejectStSpec {}
#[doc = "`reset()` method sets CORE0_DBUS_REJECT_ST to value 0"]
impl crate::Resettable for Core0DbusRejectStSpec {}

#[doc = "Register `DBUS_ACS_CNT` reader"]
pub type R = crate::R<DbusAcsCntSpec>;
#[doc = "Field `DBUS_ACS_CNT` reader - The bits are used to count the number of dbus access flash through icache."]
pub type DbusAcsCntR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - The bits are used to count the number of dbus access flash through icache."]
    #[inline(always)]
    pub fn dbus_acs_cnt(&self) -> DbusAcsCntR {
        DbusAcsCntR::new(self.bits)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`dbus_acs_cnt::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DbusAcsCntSpec;
impl crate::RegisterSpec for DbusAcsCntSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dbus_acs_cnt::R`](R) reader structure"]
impl crate::Readable for DbusAcsCntSpec {}
#[doc = "`reset()` method sets DBUS_ACS_CNT to value 0"]
impl crate::Resettable for DbusAcsCntSpec {}

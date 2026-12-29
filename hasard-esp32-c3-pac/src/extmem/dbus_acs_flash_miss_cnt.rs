#[doc = "Register `DBUS_ACS_FLASH_MISS_CNT` reader"]
pub type R = crate::R<DbusAcsFlashMissCntSpec>;
#[doc = "Field `DBUS_ACS_FLASH_MISS_CNT` reader - The bits are used to count the number of the cache miss caused by dbus access flash."]
pub type DbusAcsFlashMissCntR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - The bits are used to count the number of the cache miss caused by dbus access flash."]
    #[inline(always)]
    pub fn dbus_acs_flash_miss_cnt(&self) -> DbusAcsFlashMissCntR {
        DbusAcsFlashMissCntR::new(self.bits)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`dbus_acs_flash_miss_cnt::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DbusAcsFlashMissCntSpec;
impl crate::RegisterSpec for DbusAcsFlashMissCntSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dbus_acs_flash_miss_cnt::R`](R) reader structure"]
impl crate::Readable for DbusAcsFlashMissCntSpec {}
#[doc = "`reset()` method sets DBUS_ACS_FLASH_MISS_CNT to value 0"]
impl crate::Resettable for DbusAcsFlashMissCntSpec {}

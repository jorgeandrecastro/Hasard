#[doc = "Register `CORE0_ACS_CACHE_INT_ST` reader"]
pub type R = crate::R<Core0AcsCacheIntStSpec>;
#[doc = "Field `CORE0_IBUS_ACS_MSK_ICACHE_ST` reader - The bit is used to indicate interrupt by cpu access icache while the core0_ibus is disabled or icache is disabled which include speculative access."]
pub type Core0IbusAcsMskIcacheStR = crate::BitReader;
#[doc = "Field `CORE0_IBUS_WR_ICACHE_ST` reader - The bit is used to indicate interrupt by ibus trying to write icache"]
pub type Core0IbusWrIcacheStR = crate::BitReader;
#[doc = "Field `CORE0_IBUS_REJECT_ST` reader - The bit is used to indicate interrupt by authentication fail."]
pub type Core0IbusRejectStR = crate::BitReader;
#[doc = "Field `CORE0_DBUS_ACS_MSK_ICACHE_ST` reader - The bit is used to indicate interrupt by cpu access icache while the core0_dbus is disabled or icache is disabled which include speculative access."]
pub type Core0DbusAcsMskIcacheStR = crate::BitReader;
#[doc = "Field `CORE0_DBUS_REJECT_ST` reader - The bit is used to indicate interrupt by authentication fail."]
pub type Core0DbusRejectStR = crate::BitReader;
#[doc = "Field `CORE0_DBUS_WR_ICACHE_ST` reader - The bit is used to indicate interrupt by dbus trying to write icache"]
pub type Core0DbusWrIcacheStR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - The bit is used to indicate interrupt by cpu access icache while the core0_ibus is disabled or icache is disabled which include speculative access."]
    #[inline(always)]
    pub fn core0_ibus_acs_msk_icache_st(&self) -> Core0IbusAcsMskIcacheStR {
        Core0IbusAcsMskIcacheStR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The bit is used to indicate interrupt by ibus trying to write icache"]
    #[inline(always)]
    pub fn core0_ibus_wr_icache_st(&self) -> Core0IbusWrIcacheStR {
        Core0IbusWrIcacheStR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The bit is used to indicate interrupt by authentication fail."]
    #[inline(always)]
    pub fn core0_ibus_reject_st(&self) -> Core0IbusRejectStR {
        Core0IbusRejectStR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - The bit is used to indicate interrupt by cpu access icache while the core0_dbus is disabled or icache is disabled which include speculative access."]
    #[inline(always)]
    pub fn core0_dbus_acs_msk_icache_st(&self) -> Core0DbusAcsMskIcacheStR {
        Core0DbusAcsMskIcacheStR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - The bit is used to indicate interrupt by authentication fail."]
    #[inline(always)]
    pub fn core0_dbus_reject_st(&self) -> Core0DbusRejectStR {
        Core0DbusRejectStR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - The bit is used to indicate interrupt by dbus trying to write icache"]
    #[inline(always)]
    pub fn core0_dbus_wr_icache_st(&self) -> Core0DbusWrIcacheStR {
        Core0DbusWrIcacheStR::new(((self.bits >> 5) & 1) != 0)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`core0_acs_cache_int_st::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0AcsCacheIntStSpec;
impl crate::RegisterSpec for Core0AcsCacheIntStSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core0_acs_cache_int_st::R`](R) reader structure"]
impl crate::Readable for Core0AcsCacheIntStSpec {}
#[doc = "`reset()` method sets CORE0_ACS_CACHE_INT_ST to value 0"]
impl crate::Resettable for Core0AcsCacheIntStSpec {}

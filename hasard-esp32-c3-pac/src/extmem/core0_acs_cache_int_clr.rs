#[doc = "Register `CORE0_ACS_CACHE_INT_CLR` writer"]
pub type W = crate::W<Core0AcsCacheIntClrSpec>;
#[doc = "Field `CORE0_IBUS_ACS_MSK_IC_INT_CLR` writer - The bit is used to clear interrupt by cpu access icache while the corresponding ibus is disabled or icache is disabled which include speculative access."]
pub type Core0IbusAcsMskIcIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CORE0_IBUS_WR_IC_INT_CLR` writer - The bit is used to clear interrupt by ibus trying to write icache"]
pub type Core0IbusWrIcIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CORE0_IBUS_REJECT_INT_CLR` writer - The bit is used to clear interrupt by authentication fail."]
pub type Core0IbusRejectIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CORE0_DBUS_ACS_MSK_IC_INT_CLR` writer - The bit is used to clear interrupt by cpu access icache while the corresponding dbus is disabled or icache is disabled which include speculative access."]
pub type Core0DbusAcsMskIcIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CORE0_DBUS_REJECT_INT_CLR` writer - The bit is used to clear interrupt by authentication fail."]
pub type Core0DbusRejectIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CORE0_DBUS_WR_IC_INT_CLR` writer - The bit is used to clear interrupt by dbus trying to write icache"]
pub type Core0DbusWrIcIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - The bit is used to clear interrupt by cpu access icache while the corresponding ibus is disabled or icache is disabled which include speculative access."]
    #[inline(always)]
    pub fn core0_ibus_acs_msk_ic_int_clr(&mut self) -> Core0IbusAcsMskIcIntClrW<'_, Core0AcsCacheIntClrSpec> {
        Core0IbusAcsMskIcIntClrW::new(self, 0)
    }
    #[doc = "Bit 1 - The bit is used to clear interrupt by ibus trying to write icache"]
    #[inline(always)]
    pub fn core0_ibus_wr_ic_int_clr(&mut self) -> Core0IbusWrIcIntClrW<'_, Core0AcsCacheIntClrSpec> {
        Core0IbusWrIcIntClrW::new(self, 1)
    }
    #[doc = "Bit 2 - The bit is used to clear interrupt by authentication fail."]
    #[inline(always)]
    pub fn core0_ibus_reject_int_clr(&mut self) -> Core0IbusRejectIntClrW<'_, Core0AcsCacheIntClrSpec> {
        Core0IbusRejectIntClrW::new(self, 2)
    }
    #[doc = "Bit 3 - The bit is used to clear interrupt by cpu access icache while the corresponding dbus is disabled or icache is disabled which include speculative access."]
    #[inline(always)]
    pub fn core0_dbus_acs_msk_ic_int_clr(&mut self) -> Core0DbusAcsMskIcIntClrW<'_, Core0AcsCacheIntClrSpec> {
        Core0DbusAcsMskIcIntClrW::new(self, 3)
    }
    #[doc = "Bit 4 - The bit is used to clear interrupt by authentication fail."]
    #[inline(always)]
    pub fn core0_dbus_reject_int_clr(&mut self) -> Core0DbusRejectIntClrW<'_, Core0AcsCacheIntClrSpec> {
        Core0DbusRejectIntClrW::new(self, 4)
    }
    #[doc = "Bit 5 - The bit is used to clear interrupt by dbus trying to write icache"]
    #[inline(always)]
    pub fn core0_dbus_wr_ic_int_clr(&mut self) -> Core0DbusWrIcIntClrW<'_, Core0AcsCacheIntClrSpec> {
        Core0DbusWrIcIntClrW::new(self, 5)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core0_acs_cache_int_clr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0AcsCacheIntClrSpec;
impl crate::RegisterSpec for Core0AcsCacheIntClrSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`core0_acs_cache_int_clr::W`](W) writer structure"]
impl crate::Writable for Core0AcsCacheIntClrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CORE0_ACS_CACHE_INT_CLR to value 0"]
impl crate::Resettable for Core0AcsCacheIntClrSpec {}

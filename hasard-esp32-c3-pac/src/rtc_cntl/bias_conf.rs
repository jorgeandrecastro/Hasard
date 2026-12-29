#[doc = "Register `BIAS_CONF` reader"]
pub type R = crate::R<BiasConfSpec>;
#[doc = "Register `BIAS_CONF` writer"]
pub type W = crate::W<BiasConfSpec>;
#[doc = "Field `DG_VDD_DRV_B_SLP` reader - "]
pub type DgVddDrvBSlpR = crate::FieldReader;
#[doc = "Field `DG_VDD_DRV_B_SLP` writer - "]
pub type DgVddDrvBSlpW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `DG_VDD_DRV_B_SLP_EN` reader - "]
pub type DgVddDrvBSlpEnR = crate::BitReader;
#[doc = "Field `DG_VDD_DRV_B_SLP_EN` writer - "]
pub type DgVddDrvBSlpEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BIAS_BUF_IDLE` reader - bias buf when rtc in normal work state"]
pub type BiasBufIdleR = crate::BitReader;
#[doc = "Field `BIAS_BUF_IDLE` writer - bias buf when rtc in normal work state"]
pub type BiasBufIdleW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BIAS_BUF_WAKE` reader - bias buf when rtc in wakeup state"]
pub type BiasBufWakeR = crate::BitReader;
#[doc = "Field `BIAS_BUF_WAKE` writer - bias buf when rtc in wakeup state"]
pub type BiasBufWakeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BIAS_BUF_DEEP_SLP` reader - bias buf when rtc in sleep state"]
pub type BiasBufDeepSlpR = crate::BitReader;
#[doc = "Field `BIAS_BUF_DEEP_SLP` writer - bias buf when rtc in sleep state"]
pub type BiasBufDeepSlpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BIAS_BUF_MONITOR` reader - bias buf when rtc in monitor state"]
pub type BiasBufMonitorR = crate::BitReader;
#[doc = "Field `BIAS_BUF_MONITOR` writer - bias buf when rtc in monitor state"]
pub type BiasBufMonitorW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PD_CUR_DEEP_SLP` reader - xpd cur when rtc in sleep_state"]
pub type PdCurDeepSlpR = crate::BitReader;
#[doc = "Field `PD_CUR_DEEP_SLP` writer - xpd cur when rtc in sleep_state"]
pub type PdCurDeepSlpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PD_CUR_MONITOR` reader - xpd cur when rtc in monitor state"]
pub type PdCurMonitorR = crate::BitReader;
#[doc = "Field `PD_CUR_MONITOR` writer - xpd cur when rtc in monitor state"]
pub type PdCurMonitorW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BIAS_SLEEP_DEEP_SLP` reader - bias_sleep when rtc in sleep_state"]
pub type BiasSleepDeepSlpR = crate::BitReader;
#[doc = "Field `BIAS_SLEEP_DEEP_SLP` writer - bias_sleep when rtc in sleep_state"]
pub type BiasSleepDeepSlpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BIAS_SLEEP_MONITOR` reader - bias_sleep when rtc in monitor state"]
pub type BiasSleepMonitorR = crate::BitReader;
#[doc = "Field `BIAS_SLEEP_MONITOR` writer - bias_sleep when rtc in monitor state"]
pub type BiasSleepMonitorW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DBG_ATTEN_DEEP_SLP` reader - DBG_ATTEN when rtc in sleep state"]
pub type DbgAttenDeepSlpR = crate::FieldReader;
#[doc = "Field `DBG_ATTEN_DEEP_SLP` writer - DBG_ATTEN when rtc in sleep state"]
pub type DbgAttenDeepSlpW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `DBG_ATTEN_MONITOR` reader - DBG_ATTEN when rtc in monitor state"]
pub type DbgAttenMonitorR = crate::FieldReader;
#[doc = "Field `DBG_ATTEN_MONITOR` writer - DBG_ATTEN when rtc in monitor state"]
pub type DbgAttenMonitorW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dg_vdd_drv_b_slp(&self) -> DgVddDrvBSlpR {
        DgVddDrvBSlpR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn dg_vdd_drv_b_slp_en(&self) -> DgVddDrvBSlpEnR {
        DgVddDrvBSlpEnR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 10 - bias buf when rtc in normal work state"]
    #[inline(always)]
    pub fn bias_buf_idle(&self) -> BiasBufIdleR {
        BiasBufIdleR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - bias buf when rtc in wakeup state"]
    #[inline(always)]
    pub fn bias_buf_wake(&self) -> BiasBufWakeR {
        BiasBufWakeR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - bias buf when rtc in sleep state"]
    #[inline(always)]
    pub fn bias_buf_deep_slp(&self) -> BiasBufDeepSlpR {
        BiasBufDeepSlpR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - bias buf when rtc in monitor state"]
    #[inline(always)]
    pub fn bias_buf_monitor(&self) -> BiasBufMonitorR {
        BiasBufMonitorR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - xpd cur when rtc in sleep_state"]
    #[inline(always)]
    pub fn pd_cur_deep_slp(&self) -> PdCurDeepSlpR {
        PdCurDeepSlpR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - xpd cur when rtc in monitor state"]
    #[inline(always)]
    pub fn pd_cur_monitor(&self) -> PdCurMonitorR {
        PdCurMonitorR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - bias_sleep when rtc in sleep_state"]
    #[inline(always)]
    pub fn bias_sleep_deep_slp(&self) -> BiasSleepDeepSlpR {
        BiasSleepDeepSlpR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - bias_sleep when rtc in monitor state"]
    #[inline(always)]
    pub fn bias_sleep_monitor(&self) -> BiasSleepMonitorR {
        BiasSleepMonitorR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bits 18:21 - DBG_ATTEN when rtc in sleep state"]
    #[inline(always)]
    pub fn dbg_atten_deep_slp(&self) -> DbgAttenDeepSlpR {
        DbgAttenDeepSlpR::new(((self.bits >> 18) & 0x0f) as u8)
    }
    #[doc = "Bits 22:25 - DBG_ATTEN when rtc in monitor state"]
    #[inline(always)]
    pub fn dbg_atten_monitor(&self) -> DbgAttenMonitorR {
        DbgAttenMonitorR::new(((self.bits >> 22) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dg_vdd_drv_b_slp(&mut self) -> DgVddDrvBSlpW<'_, BiasConfSpec> {
        DgVddDrvBSlpW::new(self, 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn dg_vdd_drv_b_slp_en(&mut self) -> DgVddDrvBSlpEnW<'_, BiasConfSpec> {
        DgVddDrvBSlpEnW::new(self, 8)
    }
    #[doc = "Bit 10 - bias buf when rtc in normal work state"]
    #[inline(always)]
    pub fn bias_buf_idle(&mut self) -> BiasBufIdleW<'_, BiasConfSpec> {
        BiasBufIdleW::new(self, 10)
    }
    #[doc = "Bit 11 - bias buf when rtc in wakeup state"]
    #[inline(always)]
    pub fn bias_buf_wake(&mut self) -> BiasBufWakeW<'_, BiasConfSpec> {
        BiasBufWakeW::new(self, 11)
    }
    #[doc = "Bit 12 - bias buf when rtc in sleep state"]
    #[inline(always)]
    pub fn bias_buf_deep_slp(&mut self) -> BiasBufDeepSlpW<'_, BiasConfSpec> {
        BiasBufDeepSlpW::new(self, 12)
    }
    #[doc = "Bit 13 - bias buf when rtc in monitor state"]
    #[inline(always)]
    pub fn bias_buf_monitor(&mut self) -> BiasBufMonitorW<'_, BiasConfSpec> {
        BiasBufMonitorW::new(self, 13)
    }
    #[doc = "Bit 14 - xpd cur when rtc in sleep_state"]
    #[inline(always)]
    pub fn pd_cur_deep_slp(&mut self) -> PdCurDeepSlpW<'_, BiasConfSpec> {
        PdCurDeepSlpW::new(self, 14)
    }
    #[doc = "Bit 15 - xpd cur when rtc in monitor state"]
    #[inline(always)]
    pub fn pd_cur_monitor(&mut self) -> PdCurMonitorW<'_, BiasConfSpec> {
        PdCurMonitorW::new(self, 15)
    }
    #[doc = "Bit 16 - bias_sleep when rtc in sleep_state"]
    #[inline(always)]
    pub fn bias_sleep_deep_slp(&mut self) -> BiasSleepDeepSlpW<'_, BiasConfSpec> {
        BiasSleepDeepSlpW::new(self, 16)
    }
    #[doc = "Bit 17 - bias_sleep when rtc in monitor state"]
    #[inline(always)]
    pub fn bias_sleep_monitor(&mut self) -> BiasSleepMonitorW<'_, BiasConfSpec> {
        BiasSleepMonitorW::new(self, 17)
    }
    #[doc = "Bits 18:21 - DBG_ATTEN when rtc in sleep state"]
    #[inline(always)]
    pub fn dbg_atten_deep_slp(&mut self) -> DbgAttenDeepSlpW<'_, BiasConfSpec> {
        DbgAttenDeepSlpW::new(self, 18)
    }
    #[doc = "Bits 22:25 - DBG_ATTEN when rtc in monitor state"]
    #[inline(always)]
    pub fn dbg_atten_monitor(&mut self) -> DbgAttenMonitorW<'_, BiasConfSpec> {
        DbgAttenMonitorW::new(self, 22)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`bias_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bias_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BiasConfSpec;
impl crate::RegisterSpec for BiasConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bias_conf::R`](R) reader structure"]
impl crate::Readable for BiasConfSpec {}
#[doc = "`write(|w| ..)` method takes [`bias_conf::W`](W) writer structure"]
impl crate::Writable for BiasConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BIAS_CONF to value 0x0001_0800"]
impl crate::Resettable for BiasConfSpec {
    const RESET_VALUE: u32 = 0x0001_0800;
}

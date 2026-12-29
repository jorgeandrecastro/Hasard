#[doc = "Register `FSM_WAIT` reader"]
pub type R = crate::R<FsmWaitSpec>;
#[doc = "Register `FSM_WAIT` writer"]
pub type W = crate::W<FsmWaitSpec>;
#[doc = "Field `SARADC_XPD_WAIT` reader - saradc_xpd_wait"]
pub type SaradcXpdWaitR = crate::FieldReader;
#[doc = "Field `SARADC_XPD_WAIT` writer - saradc_xpd_wait"]
pub type SaradcXpdWaitW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `SARADC_RSTB_WAIT` reader - saradc_rstb_wait"]
pub type SaradcRstbWaitR = crate::FieldReader;
#[doc = "Field `SARADC_RSTB_WAIT` writer - saradc_rstb_wait"]
pub type SaradcRstbWaitW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `SARADC_STANDBY_WAIT` reader - saradc_standby_wait"]
pub type SaradcStandbyWaitR = crate::FieldReader;
#[doc = "Field `SARADC_STANDBY_WAIT` writer - saradc_standby_wait"]
pub type SaradcStandbyWaitW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - saradc_xpd_wait"]
    #[inline(always)]
    pub fn saradc_xpd_wait(&self) -> SaradcXpdWaitR {
        SaradcXpdWaitR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - saradc_rstb_wait"]
    #[inline(always)]
    pub fn saradc_rstb_wait(&self) -> SaradcRstbWaitR {
        SaradcRstbWaitR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - saradc_standby_wait"]
    #[inline(always)]
    pub fn saradc_standby_wait(&self) -> SaradcStandbyWaitR {
        SaradcStandbyWaitR::new(((self.bits >> 16) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - saradc_xpd_wait"]
    #[inline(always)]
    pub fn saradc_xpd_wait(&mut self) -> SaradcXpdWaitW<'_, FsmWaitSpec> {
        SaradcXpdWaitW::new(self, 0)
    }
    #[doc = "Bits 8:15 - saradc_rstb_wait"]
    #[inline(always)]
    pub fn saradc_rstb_wait(&mut self) -> SaradcRstbWaitW<'_, FsmWaitSpec> {
        SaradcRstbWaitW::new(self, 8)
    }
    #[doc = "Bits 16:23 - saradc_standby_wait"]
    #[inline(always)]
    pub fn saradc_standby_wait(&mut self) -> SaradcStandbyWaitW<'_, FsmWaitSpec> {
        SaradcStandbyWaitW::new(self, 16)
    }
}
#[doc = "digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`fsm_wait::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fsm_wait::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FsmWaitSpec;
impl crate::RegisterSpec for FsmWaitSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fsm_wait::R`](R) reader structure"]
impl crate::Readable for FsmWaitSpec {}
#[doc = "`write(|w| ..)` method takes [`fsm_wait::W`](W) writer structure"]
impl crate::Writable for FsmWaitSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FSM_WAIT to value 0x00ff_0808"]
impl crate::Resettable for FsmWaitSpec {
    const RESET_VALUE: u32 = 0x00ff_0808;
}

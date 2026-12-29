#[doc = "Register `TIMER6` reader"]
pub type R = crate::R<Timer6Spec>;
#[doc = "Register `TIMER6` writer"]
pub type W = crate::W<Timer6Spec>;
#[doc = "Field `DG_PERI_WAIT_TIMER` reader - digital peri power domain wakeup time"]
pub type DgPeriWaitTimerR = crate::FieldReader<u16>;
#[doc = "Field `DG_PERI_WAIT_TIMER` writer - digital peri power domain wakeup time"]
pub type DgPeriWaitTimerW<'a, REG> = crate::FieldWriter<'a, REG, 9, u16>;
#[doc = "Field `DG_PERI_POWERUP_TIMER` reader - digital peri power domain power on time"]
pub type DgPeriPowerupTimerR = crate::FieldReader;
#[doc = "Field `DG_PERI_POWERUP_TIMER` writer - digital peri power domain power on time"]
pub type DgPeriPowerupTimerW<'a, REG> = crate::FieldWriter<'a, REG, 7>;
impl R {
    #[doc = "Bits 16:24 - digital peri power domain wakeup time"]
    #[inline(always)]
    pub fn dg_peri_wait_timer(&self) -> DgPeriWaitTimerR {
        DgPeriWaitTimerR::new(((self.bits >> 16) & 0x01ff) as u16)
    }
    #[doc = "Bits 25:31 - digital peri power domain power on time"]
    #[inline(always)]
    pub fn dg_peri_powerup_timer(&self) -> DgPeriPowerupTimerR {
        DgPeriPowerupTimerR::new(((self.bits >> 25) & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Bits 16:24 - digital peri power domain wakeup time"]
    #[inline(always)]
    pub fn dg_peri_wait_timer(&mut self) -> DgPeriWaitTimerW<'_, Timer6Spec> {
        DgPeriWaitTimerW::new(self, 16)
    }
    #[doc = "Bits 25:31 - digital peri power domain power on time"]
    #[inline(always)]
    pub fn dg_peri_powerup_timer(&mut self) -> DgPeriPowerupTimerW<'_, Timer6Spec> {
        DgPeriPowerupTimerW::new(self, 25)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer6::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer6::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Timer6Spec;
impl crate::RegisterSpec for Timer6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer6::R`](R) reader structure"]
impl crate::Readable for Timer6Spec {}
#[doc = "`write(|w| ..)` method takes [`timer6::W`](W) writer structure"]
impl crate::Writable for Timer6Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TIMER6 to value 0x0a08_0000"]
impl crate::Resettable for Timer6Spec {
    const RESET_VALUE: u32 = 0x0a08_0000;
}

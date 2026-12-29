#[doc = "Register `TIMER3` reader"]
pub type R = crate::R<Timer3Spec>;
#[doc = "Register `TIMER3` writer"]
pub type W = crate::W<Timer3Spec>;
#[doc = "Field `WIFI_WAIT_TIMER` reader - wifi power domain wakeup time"]
pub type WifiWaitTimerR = crate::FieldReader<u16>;
#[doc = "Field `WIFI_WAIT_TIMER` writer - wifi power domain wakeup time"]
pub type WifiWaitTimerW<'a, REG> = crate::FieldWriter<'a, REG, 9, u16>;
#[doc = "Field `WIFI_POWERUP_TIMER` reader - wifi power domain power on time"]
pub type WifiPowerupTimerR = crate::FieldReader;
#[doc = "Field `WIFI_POWERUP_TIMER` writer - wifi power domain power on time"]
pub type WifiPowerupTimerW<'a, REG> = crate::FieldWriter<'a, REG, 7>;
#[doc = "Field `BT_WAIT_TIMER` reader - bt power domain wakeup time"]
pub type BtWaitTimerR = crate::FieldReader<u16>;
#[doc = "Field `BT_WAIT_TIMER` writer - bt power domain wakeup time"]
pub type BtWaitTimerW<'a, REG> = crate::FieldWriter<'a, REG, 9, u16>;
#[doc = "Field `BT_POWERUP_TIMER` reader - bt power domain power on time"]
pub type BtPowerupTimerR = crate::FieldReader;
#[doc = "Field `BT_POWERUP_TIMER` writer - bt power domain power on time"]
pub type BtPowerupTimerW<'a, REG> = crate::FieldWriter<'a, REG, 7>;
impl R {
    #[doc = "Bits 0:8 - wifi power domain wakeup time"]
    #[inline(always)]
    pub fn wifi_wait_timer(&self) -> WifiWaitTimerR {
        WifiWaitTimerR::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 9:15 - wifi power domain power on time"]
    #[inline(always)]
    pub fn wifi_powerup_timer(&self) -> WifiPowerupTimerR {
        WifiPowerupTimerR::new(((self.bits >> 9) & 0x7f) as u8)
    }
    #[doc = "Bits 16:24 - bt power domain wakeup time"]
    #[inline(always)]
    pub fn bt_wait_timer(&self) -> BtWaitTimerR {
        BtWaitTimerR::new(((self.bits >> 16) & 0x01ff) as u16)
    }
    #[doc = "Bits 25:31 - bt power domain power on time"]
    #[inline(always)]
    pub fn bt_powerup_timer(&self) -> BtPowerupTimerR {
        BtPowerupTimerR::new(((self.bits >> 25) & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:8 - wifi power domain wakeup time"]
    #[inline(always)]
    pub fn wifi_wait_timer(&mut self) -> WifiWaitTimerW<'_, Timer3Spec> {
        WifiWaitTimerW::new(self, 0)
    }
    #[doc = "Bits 9:15 - wifi power domain power on time"]
    #[inline(always)]
    pub fn wifi_powerup_timer(&mut self) -> WifiPowerupTimerW<'_, Timer3Spec> {
        WifiPowerupTimerW::new(self, 9)
    }
    #[doc = "Bits 16:24 - bt power domain wakeup time"]
    #[inline(always)]
    pub fn bt_wait_timer(&mut self) -> BtWaitTimerW<'_, Timer3Spec> {
        BtWaitTimerW::new(self, 16)
    }
    #[doc = "Bits 25:31 - bt power domain power on time"]
    #[inline(always)]
    pub fn bt_powerup_timer(&mut self) -> BtPowerupTimerW<'_, Timer3Spec> {
        BtPowerupTimerW::new(self, 25)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Timer3Spec;
impl crate::RegisterSpec for Timer3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer3::R`](R) reader structure"]
impl crate::Readable for Timer3Spec {}
#[doc = "`write(|w| ..)` method takes [`timer3::W`](W) writer structure"]
impl crate::Writable for Timer3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TIMER3 to value 0x0a08_0a08"]
impl crate::Resettable for Timer3Spec {
    const RESET_VALUE: u32 = 0x0a08_0a08;
}

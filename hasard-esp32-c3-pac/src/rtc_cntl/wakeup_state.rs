#[doc = "Register `WAKEUP_STATE` reader"]
pub type R = crate::R<WakeupStateSpec>;
#[doc = "Register `WAKEUP_STATE` writer"]
pub type W = crate::W<WakeupStateSpec>;
#[doc = "Field `WAKEUP_ENA` reader - wakeup enable bitmap"]
pub type WakeupEnaR = crate::FieldReader<u32>;
#[doc = "Field `WAKEUP_ENA` writer - wakeup enable bitmap"]
pub type WakeupEnaW<'a, REG> = crate::FieldWriter<'a, REG, 17, u32>;
impl R {
    #[doc = "Bits 15:31 - wakeup enable bitmap"]
    #[inline(always)]
    pub fn wakeup_ena(&self) -> WakeupEnaR {
        WakeupEnaR::new((self.bits >> 15) & 0x0001_ffff)
    }
}
impl W {
    #[doc = "Bits 15:31 - wakeup enable bitmap"]
    #[inline(always)]
    pub fn wakeup_ena(&mut self) -> WakeupEnaW<'_, WakeupStateSpec> {
        WakeupEnaW::new(self, 15)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`wakeup_state::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wakeup_state::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WakeupStateSpec;
impl crate::RegisterSpec for WakeupStateSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wakeup_state::R`](R) reader structure"]
impl crate::Readable for WakeupStateSpec {}
#[doc = "`write(|w| ..)` method takes [`wakeup_state::W`](W) writer structure"]
impl crate::Writable for WakeupStateSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WAKEUP_STATE to value 0x0006_0000"]
impl crate::Resettable for WakeupStateSpec {
    const RESET_VALUE: u32 = 0x0006_0000;
}

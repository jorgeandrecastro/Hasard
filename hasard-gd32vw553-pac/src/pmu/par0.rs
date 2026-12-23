#[doc = "Register `par0` reader"]
pub type R = crate::R<Par0Spec>;
#[doc = "Register `par0` writer"]
pub type W = crate::W<Par0Spec>;
#[doc = "Field `twk_wl` reader - < Wakeup time of WIFI_OFF domain"]
pub type TwkWlR = crate::FieldReader;
#[doc = "Field `twk_wl` writer - < Wakeup time of WIFI_OFF domain"]
pub type TwkWlW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `tsw_irccnt` reader - < when enter deep-sleep, switch to IRC16M clock. Wait the IRC16M COUNTER"]
pub type TswIrccntR = crate::FieldReader;
#[doc = "Field `tsw_irccnt` writer - < when enter deep-sleep, switch to IRC16M clock. Wait the IRC16M COUNTER"]
pub type TswIrccntW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `twken` reader - < use software value when wake up WIFI_OFF or not"]
pub type TwkenR = crate::BitReader;
#[doc = "Field `twken` writer - < use software value when wake up WIFI_OFF or not"]
pub type TwkenW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 8:15 - < Wakeup time of WIFI_OFF domain"]
    #[inline(always)]
    pub fn twk_wl(&self) -> TwkWlR {
        TwkWlR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:20 - < when enter deep-sleep, switch to IRC16M clock. Wait the IRC16M COUNTER"]
    #[inline(always)]
    pub fn tsw_irccnt(&self) -> TswIrccntR {
        TswIrccntR::new(((self.bits >> 16) & 0x1f) as u8)
    }
    #[doc = "Bit 31 - < use software value when wake up WIFI_OFF or not"]
    #[inline(always)]
    pub fn twken(&self) -> TwkenR {
        TwkenR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 8:15 - < Wakeup time of WIFI_OFF domain"]
    #[inline(always)]
    pub fn twk_wl(&mut self) -> TwkWlW<'_, Par0Spec> {
        TwkWlW::new(self, 8)
    }
    #[doc = "Bits 16:20 - < when enter deep-sleep, switch to IRC16M clock. Wait the IRC16M COUNTER"]
    #[inline(always)]
    pub fn tsw_irccnt(&mut self) -> TswIrccntW<'_, Par0Spec> {
        TswIrccntW::new(self, 16)
    }
    #[doc = "Bit 31 - < use software value when wake up WIFI_OFF or not"]
    #[inline(always)]
    pub fn twken(&mut self) -> TwkenW<'_, Par0Spec> {
        TwkenW::new(self, 31)
    }
}
#[doc = "< PMU parameter register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`par0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`par0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Par0Spec;
impl crate::RegisterSpec for Par0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`par0::R`](R) reader structure"]
impl crate::Readable for Par0Spec {}
#[doc = "`write(|w| ..)` method takes [`par0::W`](W) writer structure"]
impl crate::Writable for Par0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets par0 to value 0"]
impl crate::Resettable for Par0Spec {}

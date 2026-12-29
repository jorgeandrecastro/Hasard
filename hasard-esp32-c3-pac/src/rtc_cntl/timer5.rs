#[doc = "Register `TIMER5` reader"]
pub type R = crate::R<Timer5Spec>;
#[doc = "Register `TIMER5` writer"]
pub type W = crate::W<Timer5Spec>;
#[doc = "Field `MIN_SLP_VAL` reader - minimal sleep cycles in slow_clk_rtc"]
pub type MinSlpValR = crate::FieldReader;
#[doc = "Field `MIN_SLP_VAL` writer - minimal sleep cycles in slow_clk_rtc"]
pub type MinSlpValW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 8:15 - minimal sleep cycles in slow_clk_rtc"]
    #[inline(always)]
    pub fn min_slp_val(&self) -> MinSlpValR {
        MinSlpValR::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 8:15 - minimal sleep cycles in slow_clk_rtc"]
    #[inline(always)]
    pub fn min_slp_val(&mut self) -> MinSlpValW<'_, Timer5Spec> {
        MinSlpValW::new(self, 8)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer5::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer5::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Timer5Spec;
impl crate::RegisterSpec for Timer5Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer5::R`](R) reader structure"]
impl crate::Readable for Timer5Spec {}
#[doc = "`write(|w| ..)` method takes [`timer5::W`](W) writer structure"]
impl crate::Writable for Timer5Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TIMER5 to value 0x8000"]
impl crate::Resettable for Timer5Spec {
    const RESET_VALUE: u32 = 0x8000;
}

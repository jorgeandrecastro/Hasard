#[doc = "Register `INT_CLR_TIMERS` writer"]
pub type W = crate::W<IntClrTimersSpec>;
#[doc = "Field `T0_INT_CLR` writer - t0_int_clr"]
pub type T0IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WDT_INT_CLR` writer - wdt_int_clr"]
pub type WdtIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - t0_int_clr"]
    #[inline(always)]
    pub fn t0_int_clr(&mut self) -> T0IntClrW<'_, IntClrTimersSpec> {
        T0IntClrW::new(self, 0)
    }
    #[doc = "Bit 1 - wdt_int_clr"]
    #[inline(always)]
    pub fn wdt_int_clr(&mut self) -> WdtIntClrW<'_, IntClrTimersSpec> {
        WdtIntClrW::new(self, 1)
    }
}
#[doc = "INT_CLR_TIMG_REG\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_clr_timers::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntClrTimersSpec;
impl crate::RegisterSpec for IntClrTimersSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`int_clr_timers::W`](W) writer structure"]
impl crate::Writable for IntClrTimersSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets INT_CLR_TIMERS to value 0"]
impl crate::Resettable for IntClrTimersSpec {}

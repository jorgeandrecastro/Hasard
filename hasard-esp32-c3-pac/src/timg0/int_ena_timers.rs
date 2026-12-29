#[doc = "Register `INT_ENA_TIMERS` reader"]
pub type R = crate::R<IntEnaTimersSpec>;
#[doc = "Register `INT_ENA_TIMERS` writer"]
pub type W = crate::W<IntEnaTimersSpec>;
#[doc = "Field `T0_INT_ENA` reader - t0_int_ena"]
pub type T0IntEnaR = crate::BitReader;
#[doc = "Field `T0_INT_ENA` writer - t0_int_ena"]
pub type T0IntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WDT_INT_ENA` reader - wdt_int_ena"]
pub type WdtIntEnaR = crate::BitReader;
#[doc = "Field `WDT_INT_ENA` writer - wdt_int_ena"]
pub type WdtIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - t0_int_ena"]
    #[inline(always)]
    pub fn t0_int_ena(&self) -> T0IntEnaR {
        T0IntEnaR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - wdt_int_ena"]
    #[inline(always)]
    pub fn wdt_int_ena(&self) -> WdtIntEnaR {
        WdtIntEnaR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - t0_int_ena"]
    #[inline(always)]
    pub fn t0_int_ena(&mut self) -> T0IntEnaW<'_, IntEnaTimersSpec> {
        T0IntEnaW::new(self, 0)
    }
    #[doc = "Bit 1 - wdt_int_ena"]
    #[inline(always)]
    pub fn wdt_int_ena(&mut self) -> WdtIntEnaW<'_, IntEnaTimersSpec> {
        WdtIntEnaW::new(self, 1)
    }
}
#[doc = "INT_ENA_TIMG_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`int_ena_timers::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_ena_timers::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntEnaTimersSpec;
impl crate::RegisterSpec for IntEnaTimersSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`int_ena_timers::R`](R) reader structure"]
impl crate::Readable for IntEnaTimersSpec {}
#[doc = "`write(|w| ..)` method takes [`int_ena_timers::W`](W) writer structure"]
impl crate::Writable for IntEnaTimersSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets INT_ENA_TIMERS to value 0"]
impl crate::Resettable for IntEnaTimersSpec {}
